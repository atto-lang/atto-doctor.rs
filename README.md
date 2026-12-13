# Locate the Atto compiler backend

Report which compiler path the standalone CLI would select under the current environment, using JAR override, native override, the compiler beside the Atto CLI, then PATH lookup. For the JAR case, also resolve Java.

## Input

The probe reads `ORESLANG_COMPILER_JAR`, `ORESLANG_COMPILER` and `PATH`. Supply `--cli PATH` to check a particular Atto CLI installation. The current probe checks file availability and Unix execute bits.

## Run

```sh
env -u ORESLANG_COMPILER_JAR ORESLANG_COMPILER=/absolute/path/to/atto-java cargo run --locked
```

Expected stdout:

```text
ORESLANG_COMPILER: /absolute/path/to/atto-java
```

Use an existing executable path for the example. A located backend exits 0 and an unusable configuration exits 2.

Run the Rust tests with `cargo test --locked`.

## Future work

The probe checks the JAR starts with a ZIP local file header and locates files without launching them. Version and runtime compatibility checks and integration into the unified Atto CLI are future work.

## CLI layout

The sole package lives at `cli/Cargo.toml` with entry point `cli/src/main.rs`. The root virtual workspace preserves root `cargo run --locked`, `cargo test --locked`, binary names and the existing lockfile. Existing integration tests remain in `tests/` and are explicitly registered. Metadata does not authorize release or MCP registration.
