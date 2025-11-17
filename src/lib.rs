#![allow(non_snake_case)]

/*
  Lightweight, documented DLL entry-point template using the `windows` crate.

  Behavior:
  - DllMain is exported and handles DLL_PROCESS_ATTACH.
  - On attach, spawns a new thread (MainThread) where long-running work occurs.
  - MainThread loops until VK_ESCAPE is pressed, then shows MessageBoxA and calls FreeLibraryAndExitThread.
  - All Windows API usage is performed via the `windows` crate.
*/

use std::mem::transmute;
use std::ptr::null_mut;
use windows::Win32::Foundation::{CloseHandle, HINSTANCE, HMODULE};
use windows::Win32::System::LibraryLoader::{DisableThreadLibraryCalls, FreeLibraryAndExitThread};
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows::Win32::System::Threading::{
    CreateThread, LPTHREAD_START_ROUTINE, Sleep, THREAD_CREATION_FLAGS,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::{MB_OK, MessageBoxA};
use windows::core::{BOOL, s};

/*
Main thread that runs inside the target process.

Safety:
- This function runs as a raw thread entry (extern "system"), so it is fully unsafe.
- Keep logic here minimal and carefully audit any further unsafe operations.
*/

unsafe extern "system" fn MainThread(param: *mut std::ffi::c_void) {
    unsafe {
        // Loop until Escape key is pressed. Small sleep to avoid busy-waiting.
        loop {
            let is_esc = GetAsyncKeyState(VK_ESCAPE.0 as i32);
            if is_esc != 0 {
                break;
            }
            // Brief sleep to yield CPU (milliseconds)
            Sleep(1);
        }

        // Proof-of-life: show a simple ANSI message box on exit.
        // Use MessageBoxA for ASCII; MessageBoxW would be the UTF-16/Unicode variant.
        let _ = MessageBoxA(None, s!("Injected DLL: exiting"), s!("Notice"), MB_OK);

        // Free the module and exit the thread. The HINSTANCE was passed in via param.
        // FreeLibraryAndExitThread will decrement the DLL refcount and terminate the thread.
        FreeLibraryAndExitThread(HINSTANCE(param).into(), 0);
    }
}
/*
DllMain: exported entry point called by the loader.

When fdwReason == DLL_PROCESS_ATTACH we create a new thread to run our main logic.
We avoid performing heavy work directly inside DllMain to prevent loader lock issues.

Safety:
- DllMain must be extern "system" and no_mangle so Windows can call it.
- Keep operations here minimal and do not call functions that may load other DLLs
  or perform complex allocations while inside the loader lock.
*/

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(
    hinstDLL: HINSTANCE,
    fdwReason: u32,
    _lpvReserved: *mut std::ffi::c_void,
) -> BOOL {
    unsafe {
        // DisableThreadLibraryCalls and discard return value
        let _ = DisableThreadLibraryCalls(HMODULE::from(hinstDLL));

        if fdwReason == DLL_PROCESS_ATTACH {
            // Prepare a thread proc pointer. We transmute the Rust function pointer into
            // the LPTHREAD_START_ROUTINE expected by CreateThread.
            let thread_proc: LPTHREAD_START_ROUTINE = Some(transmute(MainThread as usize));

            // Create the thread. We pass the HINSTANCE as the thread parameter so the
            // thread can call FreeLibraryAndExitThread with it.

            let handle = CreateThread(
                Some(null_mut()),         // lpThreadAttributes
                0,                        // dwStackSize (default)
                thread_proc,              // lpStartAddress
                Some(hinstDLL.0),         // lpParameter (HINSTANCE as usize)
                THREAD_CREATION_FLAGS(0), // dwCreationFlags
                Some(null_mut()),         // lpThreadId
            );

            // If thread creation succeeded, close our local handle. The thread continues to run.
            if let Ok(h) = handle {
                if !h.is_invalid() {
                    let _ = CloseHandle(h);
                }
            }
            // If CreateThread failed, there's not much we can safely do inside DllMain.
        }
    }
    // Return TRUE to indicate successful initialization.
    BOOL(1)
}
