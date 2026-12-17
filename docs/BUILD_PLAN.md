# Build plan

## P0 — Evidence and compatibility
- [ ] Recheck the newest official Horizon Nightly.
- [ ] Fetch the exact-build SDK manifest and signed checksum files.
- [ ] Verify every downloaded SDK asset against the manifest/checksum.
- [ ] Inspect `api-source`, `calls.json`, `surface.json`, build data, and platform target.
- [ ] Document exact native package contract and client hooks.
**Gate:** no Rust native integration until the package format and entrypoint are proven.

## P1 — Native hello-world
- [ ] Create minimal Horizon native mod using only verified SDK surface.
- [ ] Build for Windows GNU target used by the intended Horizon runtime.
- [ ] Install into a clean test instance.
- [ ] Verify load, unload/restart behavior, and logs.
**Gate:** repeatable CI artifact and successful in-game load.

## P2 — Domain/audio foundation
- [x] Pure playback request model.
- [x] Pitch/volume policy primitives.
- [x] Reverb profile interpolation model.
- [ ] Config schema, validation, profiles, migration.
- [ ] Resource identifiers and replacement resolver.
- [ ] Audio-thread-safe event queue design.
**Gate:** unit tests and documented behavior.

## P3 — First user-visible vertical slice
- [ ] Implement one simple sound replacement using verified API.
- [ ] Implement per-sound volume and pitch settings.
- [ ] Add config persistence and default profile.
- [ ] Runtime test on pinned Nightly.
**Gate:** no crash, expected playback, config survives restart.

## P4 — Environmental audio
- [ ] Determine available spatial/audio filter hooks.
- [ ] Implement air/water profile handling and smooth transitions.
- [ ] Add material influence only where supported.
- [ ] Add performance and edge-case tests.

## P5 — Feature families
- [ ] Footsteps and block interactions.
- [ ] Combat and projectile sounds.
- [ ] Inventory, crafting, and GUI sounds.
- [ ] Movement/equipment sounds.
- [ ] Profiles, UI, keybinds and settings.

## P6 — Release
- [ ] Full regression matrix.
- [ ] Compatibility metadata exact-match.
- [ ] Licensing and dependency audit.
- [ ] Reproducible artifact and SHA-256.
- [ ] Release notes state supported and missing features.
