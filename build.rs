use std::env;
use std::io;

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .set("ProductName", "NOTEPAD2")
            .set("FileDescription", "NOTEPAD2 text editor")
            .set("OriginalFilename", "NOTEPAD2.exe")
            .compile()?;
    }
    Ok(())
}
