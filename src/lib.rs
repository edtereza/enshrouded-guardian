//! Enshrouded Server Guardian for Shroudtopia and Kiln.

mod scan;
mod access;
mod updates;
mod publication;
mod updater;
#[path="updater/common.rs"]
mod updater_common;
mod chat;
mod compatibility;
mod continuity;
mod state;
mod install;
mod logging;
mod save;
mod storage_migration;

use core::ffi::c_void;

mod shroudtopia {
    use super::{c_void, install, logging};
    use std::sync::OnceLock;
    use windows_sys::Win32::System::LibraryLoader::{
        GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN,
    };

    extern "C" {
        fn guardian_shroudtopia_factory() -> *mut c_void;
    }

    #[no_mangle]
    pub unsafe extern "C" fn CreateModInstance() -> *mut c_void {
        guardian_shroudtopia_factory()
    }

    #[no_mangle]
    unsafe extern "C" fn guardian_activate() -> bool {
        static ATIVO: OnceLock<bool> = OnceLock::new();
        *ATIVO.get_or_init(|| {
            let mut modulo = core::ptr::null_mut();
            // Installed hooks refer to this DLL for the lifetime of the process.
            if GetModuleHandleExW(
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
                guardian_activate as *const () as *const u16,
                &mut modulo,
            ) == 0 {
                return false;
            }
            install::instalar()
        })
    }

    #[no_mangle]
    extern "C" fn guardian_restart_required() {
        logging::log("Restart the server to deactivate the Guardian.");
    }
}
