//! Chores of the repository. Run with `cargo xtask <command>`.

mod bundle;
mod host;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const HELP: &str = "\
Usage: cargo xtask <command>

  bundle                       build the plugins and the app into target/bundled
  check-vst3 [file]            load every bundled plugin in a small test host
  check-window [name] [file]   open every window there (or one), click, resize, take pictures
                               (Windows; into target/window)
";

/// The folder of the workspace, wherever the command is started.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask lies in the workspace").to_owned()
}

fn bundled() -> PathBuf {
    bundle::vst3_file(&bundle::folder(&root()))
}

/// Several processes check a share of the plugins each.
fn check_all(file: &Path) -> Result<bool> {
    const PARTS: usize = 3;
    let me = std::env::current_exe()?;
    let start = |k: usize| Command::new(&me).arg("check-part").arg(file).args([k.to_string(), PARTS.to_string()]).spawn();
    let children: Vec<_> = (0..PARTS).map(start).collect::<std::io::Result<_>>()?;
    let mut good = true;
    for mut child in children {
        good &= child.wait()?.success();
    }
    Ok(good)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let pictures = root().join("target/window");
    let result = match args[..] {
        ["bundle"] => bundle::bundle(&root()).map(|_| true),
        ["check-vst3"] => check_all(&bundled()),
        ["check-vst3", file] => check_all(Path::new(file)),
        ["check-part", file, part, parts] => host::check(Path::new(file), part.parse().unwrap_or(0), parts.parse().unwrap_or(1)),
        ["check-window"] => host::check_window(&bundled(), &pictures, None),
        ["check-window", name] => host::check_window(&bundled(), &pictures, Some(name)),
        ["check-window", name, file] => host::check_window(Path::new(file), &pictures, Some(name).filter(|n| *n != "all")),
        _ => {
            eprint!("{HELP}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
