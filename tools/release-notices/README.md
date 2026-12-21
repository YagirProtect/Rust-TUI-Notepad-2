# Supplemental dependency notices

Some dependency archives omit their upstream license files. These copies come from the
exact repository commits recorded by the corresponding archives in `.cargo_vcs_info.json`.
[sources.json](sources.json) records package/version, source commit, URL, and local filename.
The texts are preserved without editing; their own terms apply.

The packager uses a supplemental copy only when a dependency has no discoverable notice
files and its name/version match. A version upgrade therefore requires a fresh review.
The resulting archive records the source URLs in `third_party/manifest.json`.

Keep supplemental notices separate from project licensing. Do not substitute a generic
license template or a newer upstream notice for the package's actual attribution.
