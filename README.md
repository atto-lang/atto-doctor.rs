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

## CLI contract

Current standalone doctor is a file-availability probe, not the launcher's `atto doctor` command. It accepts `--cli PATH`, reads `ORESLANG_COMPILER_JAR`, `ORESLANG_COMPILER` and `PATH`, and exits 0 for a located candidate or 2 for unusable configuration. It does not execute compiler or runtime. The [inventory/layout candidate](https://github.com/atto-lang/atto-cli-spec.md/pull/5) distinguishes these two owners and does not equate their behavior.

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; a descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
