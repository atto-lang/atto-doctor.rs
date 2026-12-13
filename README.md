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


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang toolchain diagnostics CLI.

### Responsibilities

Inspect compiler, runtime and dependency prerequisites.

### Command-line interface

Target launcher interface:

```bash
atto doctor --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-doctor.rs |
| Language | Rust |
| Category | diagnostics |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, diagnostics |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
