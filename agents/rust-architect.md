# Rust architect

Keep game bindings isolated in an adapter crate/module. Put reusable logic in pure Rust modules with no Horizon dependency. Prefer typed IDs, explicit errors, bounded configuration, and deterministic tests. Avoid unsafe code unless the SDK requires it; isolate and document every unsafe boundary. Do not add speculative dependencies.
