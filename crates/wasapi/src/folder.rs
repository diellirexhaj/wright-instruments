//! Where the player keeps music, which is not always the folder of that name in the home folder.

use std::ffi::c_void;
use std::path::PathBuf;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::core::{GUID, HRESULT, PWSTR};

const MUSIC: GUID = GUID::from_u128(0x4bd8d571_6d19_48d3_be97_422220080e43);

#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetKnownFolderPath(id: *const GUID, flags: u32, token: *mut c_void, path: *mut PWSTR) -> HRESULT;
}

/// The music folder of whoever is signed in.
pub fn music() -> Option<PathBuf> {
    let mut path = PWSTR::null();
    // SAFETY: the system writes a pointer to a text that ends with a zero. It is read once and
    // freed in any case, as the documentation asks for.
    unsafe {
        let done = SHGetKnownFolderPath(&MUSIC, 0, std::ptr::null_mut(), &mut path);
        let text = if done.is_ok() && !path.is_null() { path.to_string().ok() } else { None };
        CoTaskMemFree(Some(path.0 as *const c_void));
        text.map(PathBuf::from)
    }
}

/// Prints into the console that the program was started from, if there is one. Programs with a
/// window do not have that by themselves.
pub fn attach_console() {
    use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: takes a number and changes only where this process prints. Without a console it
    // fails, and nothing is printed.
    let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
}

#[cfg(test)]
mod tests {
    #[test]
    fn there_is_a_music_folder() {
        assert!(super::music().is_some_and(|p| p.is_absolute()));
    }
}
