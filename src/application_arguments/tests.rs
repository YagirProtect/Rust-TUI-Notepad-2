use super::ApplicationArguments;
use std::ffi::OsString;
use std::path::PathBuf;

#[test]
fn paths_keep_order_spaces_unicode_and_the_original_working_directory() {
    let directory = std::env::temp_dir();
    let absolute = directory.join("absolute.txt");
    let values = vec![
        OsString::from("файл с пробелами.txt"),
        absolute.clone().into_os_string(),
        OsString::from("--plugin=value"),
        OsString::from("--"),
        OsString::from("-notes.txt"),
    ];
    let input =
        ApplicationArguments::new(PathBuf::from("editor"), directory.clone(), values.clone());
    assert_eq!(input.values, values);
    assert_eq!(
        input.files,
        [
            directory.join("файл с пробелами.txt"),
            absolute,
            directory.join("-notes.txt")
        ]
    );
}

#[cfg(unix)]
#[test]
fn native_argument_bytes_are_preserved() {
    use std::os::unix::ffi::OsStringExt;
    let value = OsString::from_vec(vec![0xff, b'.', b't', b'x', b't']);
    let input =
        ApplicationArguments::new(PathBuf::new(), PathBuf::from("/tmp"), vec![value.clone()]);
    assert_eq!(input.values[0], value);
    assert_eq!(input.files[0].file_name(), Some(value.as_os_str()));
}
