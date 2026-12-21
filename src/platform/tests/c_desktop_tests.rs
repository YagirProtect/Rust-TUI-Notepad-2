use crate::platform::desktop::{launcher_command, spawn_launcher};
use std::{ffi::OsStr, io, path::Path};

#[test]
fn desktop_launchers_receive_paths_as_one_literal_argument() {
    let path = std::env::temp_dir().join("Видео с пробелами & $HOME; 'film'.mp4");
    for launcher in ["xdg-open", "/usr/bin/open"] {
        let command = launcher_command(OsStr::new(launcher), &path);
        assert_eq!(command.get_program(), OsStr::new(launcher));
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            vec![path.as_os_str()]
        );
    }
}

#[test]
fn a_missing_launcher_returns_an_error_without_starting_an_application() {
    let command = launcher_command(
        OsStr::new("notepad2-nonexistent-test-opener-90a1fd"),
        Path::new("video.mp4"),
    );
    assert_eq!(
        spawn_launcher(command).unwrap_err().kind(),
        io::ErrorKind::NotFound
    );
}
