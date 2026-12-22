# Third-party code and media

The MIT license at the repository root covers this project's own source and documentation.
It does not relicense dependencies, externally downloaded assets, or media.

Rust dependency versions are recorded in `Cargo.lock`; use the dependency packages'
license files and Cargo metadata when distributing binaries. Lua is embedded through
`mlua` with its vendored Lua 5.4 backend. The release packaging tool includes license
files for resolved dependencies; review its notice manifest before publishing.
When a crate omits the notice from its package, version-matched upstream copies and
their provenance are kept in `tools/release-notices` in the source tree. The archive's
`third_party/manifest.json` records source URLs for those supplemental copies.

## Bad Apple demonstration

The optional example includes concatenated ASCII frames from
[trung-kieen/bad-apple-ascii](https://github.com/trung-kieen/bad-apple-ascii/tree/6c065549ffc925799e85d7cf6dfb4c375d297c24).
The optional downloader can recreate the bundled file from that pinned revision.
The source repository's availability does not grant a blanket license to the original
animation, music, or converted frames. No rights to those works are asserted here.
The project's MIT license does not relicense these third-party frames. Binary release
packages exclude the frame dataset. No MP4 or music file is included in the repository
or release packages. Users are responsible for obtaining any additional media they use lawfully.

## Tools and icon

The application icon's editable SVG and ICO are project assets covered by the root
license. Development tools such as Rust, StyLua, and resource compilers have their own
licenses and are not bundled in application releases.
