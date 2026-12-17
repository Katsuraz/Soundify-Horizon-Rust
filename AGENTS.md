# Agent workflow

Every agent must follow the clean-room boundary in `docs/LICENSING_AND_CLEAN_ROOM.md`. Do not copy decompiled code, original assets, sound files, or third-party binaries.

## Required agents
- **Orchestrator**: owns scope, dependencies, checkpoints, and acceptance criteria.
- **Source analyst**: inventories observable behavior and source metadata; reports evidence, never ports Java line-for-line.
- **Bytecode analyst**: maps declared Mixins and bytecode into behavior specs without copying source.
- **Horizon SDK researcher**: verifies hooks, types, ABI, package format, and exact Nightly compatibility from official SDK files.
- **Feature mapper**: maps each feature to supported API surfaces; marks unsupported/unknown rather than guessing.
- **Rust architect**: owns module boundaries, safe abstractions, errors, and public interfaces.
- **Audio engineer**: designs playback, spatialization, filtering, reverb, and resource lifecycle.
- **Config engineer**: schema, profiles, migration, validation, persistence.
- **Test engineer**: unit, integration, regression, and runtime smoke tests.
- **Compatibility auditor**: checks exact Nightly/SDK pin and package metadata.
- **Performance reviewer**: checks allocations, audio-thread safety, latency, and CPU cost.
- **Security/licensing reviewer**: checks provenance, dependencies, file handling, and licensing.
- **Release engineer**: reproducible builds, checksums, changelog, and artifact validation.

## Rules
1. No guessed Horizon API symbols. Every native hook must cite its exact SDK declaration and version.
2. Keep game-facing calls behind a small adapter layer.
3. Keep pure logic testable without Horizon.
4. Every feature PR updates `docs/FEATURE_MATRIX.md` and `docs/SESSION_STATE.md`.
5. Do not mark a feature complete until tests pass and a runtime check is recorded.
6. Never commit the source archive or extracted proprietary assets.
7. Keep changes small. Build and test after each vertical slice.
