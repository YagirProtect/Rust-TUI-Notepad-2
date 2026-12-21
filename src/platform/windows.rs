use std::io;
use std::path::Path;

pub(super) fn open_associated(path: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows_sys::Win32::System::Com::{
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let mut filename: Vec<u16> = path.as_os_str().encode_wide().collect();
    if filename.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Путь содержит NUL",
        ));
    }
    filename.push(0);
    let operation: Vec<u16> = "open\0".encode_utf16().collect();

    // SAFETY: strings are NUL-terminated and live until return. HWND and optional
    // arguments are NULL. Each successful CoInitializeEx is balanced by cleanup.
    let result = unsafe {
        let initialized = CoInitializeEx(
            ptr::null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32,
        );
        if initialized < 0 {
            return Err(io::Error::other(format!(
                "Не удалось инициализировать COM: {initialized:#x}"
            )));
        }
        let result = ShellExecuteW(
            ptr::null_mut(),
            operation.as_ptr(),
            filename.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        ) as isize;
        CoUninitialize();
        result
    };

    if result <= 32 {
        return Err(io::Error::other(format!(
            "Windows не смогла открыть {} стандартной программой (код {result})",
            path.display(),
        )));
    }
    Ok(())
}
