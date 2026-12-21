# Application icon

`icon.svg` is the editable vector source. `icon.ico` contains transparent 32-bit
images at 16, 24, 32, 48, 64, 128, and 256 pixels and is checked into the repository.
When updating the artwork, export all these sizes back into the ICO as well.

`build.rs` embeds the ICO and product metadata into Windows executables using
[winresource](https://docs.rs/winresource/). MSVC builds need the Windows SDK resource
compiler; GNU Windows targets need the corresponding MinGW resource tools.
Other target operating systems skip resource compilation. The icon is embedded at
build time and does not need to be distributed as a separate runtime file.

This is the executable's Explorer icon. A console hosted in Windows Terminal may
show the terminal profile's icon in its tab instead of the executable's icon.
