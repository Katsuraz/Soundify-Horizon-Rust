# Horizon API map

Target:
- Game commit: `7ec3f5b`
- Exact SDK: `sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19`
- Official release: https://github.com/horizon-rust/horizon/releases/tag/sdk-7ec3f5b46c2cd06bff377e8080bffef3e7edff19

## Confirmed at release-note level
The official Nightly changelog explicitly lists:
- `play_local_pcm`: a client mod can play its own samples.
- A client mod can pause, resume, or stop the sounds of one source.
- Client hooks for keybind enumeration/assignment and options pages are listed.
- `ConfigFiles::delete` is listed for owned config/data files.

These are confirmed feature names/descriptions from the official release notes only. The exact Rust signatures, argument types, ownership/lifetime rules, audio format/sample rate requirements, and thread constraints have **not** yet been inspected. Do not call these from code until the SDK declarations are checked.

## Required surfaces
- Native mod manifest and entrypoint.
- Exact `play_local_pcm` declaration and audio buffer format.
- Sound source control API (pause/resume/stop) and source handle lifecycle.
- Positional audio and listener state.
- Audio event/hook registration and replacement feasibility.
- Filters/effects/reverb, if exposed.
- Resource pack/resource lookup and sound replacement.
- Config read/write, migration, and deletion.
- Keybind and UI/settings registration.
- Logging and error reporting.
- Build/package tooling and Windows target.

## Verification ledger
| Surface | Evidence | Status |
|---|---|---|
| Play custom client PCM | Nightly release notes mention `play_local_pcm` | Feature confirmed; signature unverified |
| Pause/resume/stop one sound source | Nightly release notes mention source control | Feature confirmed; signature unverified |
| Config file deletion | `ConfigFiles::delete` in release notes | Feature confirmed; signature unverified |
| Keybind/options page hooks | Release notes mention `all_keybinds`, `set_keybind`, `options_page` | Feature confirmed; signature unverified |
| Sound replacement/interception | No exact declaration inspected | Unknown |
| Environmental reverb/filter | No exact declaration inspected | Unknown |

## SDK artifact identities
The official GitHub release metadata lists:
- `api-source.tar.xz` SHA-256: `8df4ab67df84006732fc49ef6de68fb02136a10ade4747e61c4202354237862a`
- `api-x86_64-pc-windows-gnu.tar.xz` SHA-256: `08a8ac37089edfdb1709a0efcfa7d97316417c74ca656445b318544e27ce32bc`
- `sdk.json` SHA-256: `01913d2ff792c6576a09511dd779378412b83c840c60a005871d1385dd3866e6`
- `surface.json` SHA-256: `1bb50067af03ad3f40321d0ac1657f14951696d43e3c790b3ffe9b9677d7b463`
- `calls.json` SHA-256: `b7fd8392170f62dfc5185f483941b7300e3178b7c3359d43e4ab37719ec144c9`

The release also provides signed `SHA256SUMS` and `SHA256SUMS.sig`. Verify signatures and downloaded file hashes before use. Do not commit large SDK binaries to this project.

## Next
Obtain and inspect the exact SDK declarations for the four confirmed surfaces above, then add code only against those signatures.
