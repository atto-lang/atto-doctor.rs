use std::{
    env,
    ffi::{OsStr, OsString},
    path::{Path, PathBuf},
    process::ExitCode,
};

const DEFAULT: &str = "oreslang-compiler";

#[derive(Debug, PartialEq, Eq)]
enum Backend {
    Jar(PathBuf),
    Executable {
        origin: &'static str,
        program: OsString,
    },
}

fn select(
    jar: Option<OsString>,
    override_program: Option<OsString>,
    cli: Option<&Path>,
) -> Backend {
    if let Some(jar) = jar {
        return Backend::Jar(jar.into());
    }
    if let Some(program) = override_program {
        return Backend::Executable {
            origin: "ORESLANG_COMPILER",
            program,
        };
    }
    if let Some(cli) = cli {
        let candidate = cli.with_file_name(format!("{DEFAULT}{}", env::consts::EXE_SUFFIX));
        if candidate.is_file() {
            return Backend::Executable {
                origin: "beside Atto CLI",
                program: candidate.into(),
            };
        }
    }
    Backend::Executable {
        origin: "PATH",
        program: DEFAULT.into(),
    }
}

#[cfg(unix)]
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|info| info.is_file() && info.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn executable(path: &Path) -> bool {
    path.is_file()
}

fn locate(program: &OsStr, paths: Option<&OsStr>) -> Option<PathBuf> {
    if program.is_empty() {
        return None;
    }
    let path = Path::new(program);
    if path.is_absolute()
        || path
            .parent()
            .is_some_and(|parent| !parent.as_os_str().is_empty())
    {
        return executable(path).then(|| path.to_owned());
    }
    paths.and_then(|value| {
        env::split_paths(value)
            .map(|dir| dir.join(path))
            .find(|candidate| executable(candidate))
    })
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let paths = env::var_os("PATH");
    let cli = match args.as_slice() {
        [] => locate(OsStr::new("atto"), paths.as_deref()).and_then(|p| p.canonicalize().ok()),
        [flag, value] if flag == "--cli" => {
            let cli = std::fs::canonicalize(value).map_err(|e| format!("Atto CLI path: {e}"))?;
            if !executable(&cli) {
                return Err(format!("Atto CLI is not executable: {}", cli.display()));
            }
            Some(cli)
        }
        _ => return Err("usage: atto-doctor [--cli PATH]".into()),
    };
    match select(
        env::var_os("ORESLANG_COMPILER_JAR"),
        env::var_os("ORESLANG_COMPILER"),
        cli.as_deref(),
    ) {
        Backend::Jar(jar) => {
            use std::io::Read;
            if !jar.is_file() {
                return Err(format!("compiler JAR missing: {}", jar.display()));
            }
            let mut signature = [0; 4];
            if std::fs::File::open(&jar)
                .and_then(|mut file| file.read_exact(&mut signature))
                .is_err()
                || signature != *b"PK\x03\x04"
            {
                return Err(format!(
                    "compiler JAR lacks a ZIP local file header: {}",
                    jar.display()
                ));
            }
            let java =
                locate(OsStr::new("java"), paths.as_deref()).ok_or("java missing from PATH")?;
            println!(
                "ORESLANG_COMPILER_JAR: {} -jar {}",
                java.display(),
                jar.display()
            );
        }
        Backend::Executable { origin, program } => {
            let resolved = locate(&program, paths.as_deref()).ok_or_else(|| {
                format!(
                    "{origin}: compiler unavailable: {}",
                    program.to_string_lossy()
                )
            })?;
            println!("{origin}: {}", resolved.display());
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jar_takes_precedence_over_native_override() {
        assert_eq!(
            select(Some("sample.jar".into()), Some("local".into()), None),
            Backend::Jar("sample.jar".into())
        );
    }

    #[test]
    fn reports_override_and_path_defaults() {
        assert_eq!(
            select(None, Some("custom".into()), None),
            Backend::Executable {
                origin: "ORESLANG_COMPILER",
                program: "custom".into()
            }
        );
        assert_eq!(
            select(None, None, None),
            Backend::Executable {
                origin: "PATH",
                program: DEFAULT.into()
            }
        );
        assert_eq!(locate(OsStr::new(""), None), None);
    }
}
