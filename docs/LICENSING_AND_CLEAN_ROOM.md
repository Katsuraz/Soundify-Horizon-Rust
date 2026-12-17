# Licensing and clean-room rules

The supplied Fabric archive declares **All Rights Reserved**. Its description also attributes a third-party crack. Treat the archive as untrusted and proprietary source material.

Allowed in this repository:
- Factual metadata such as mod id, version, dependency names, class counts, and declared entrypoint names.
- High-level feature descriptions and independently written behavioral requirements.
- Independently authored Rust code based on Horizon's public API.
- References to public Horizon SDK documentation and exact SDK declarations.

Do not commit:
- Original JAR/ZIP or extracted archive.
- Decompiled Java source, copied bytecode, or translated code.
- Original audio, textures, icons, fonts, or other proprietary assets.
- Bundled third-party binaries copied from the archive.
- Any asset unless its license and provenance have been independently verified.

Dependencies must be added from their authoritative package registries with compatible licenses recorded. Prefer a fresh implementation over reusing bundled libraries. Do not remove attribution or license notices from third-party code.

This is an engineering hygiene note, not legal advice. If distribution scope changes, obtain a proper licensing review.
