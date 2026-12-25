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
  check-stack [KB] [file]      run every plugin on a thread with a small stack (256 KB)
  check-random [n] [file]      play every plugin with n series of random parameters (4)
  check-unload [file]          close every plugin, unload the file and see that nothing still runs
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

/// Runs each plugin in a process of its own on a small stack.
fn check_stack(kb: &str, file: &Path) -> Result<bool> {
    let me = std::env::current_exe()?;
    let mut good = true;
    for part in 0..host::count(file)? {
        let status = Command::new(&me).arg("check-small").arg(file).args([&part.to_string(), kb]).status()?;
        if !status.success() {
            println!("plugin {part} FAILED with {kb} KB: {status}");
            good = false;
        }
    }
    Ok(good)
}

/// Loads, plays and unloads every plugin in a process of its own.
fn check_unload(file: &Path) -> Result<bool> {
    let me = std::env::current_exe()?;
    let mut good = true;
    for part in 0..host::count(file)? {
        let status = Command::new(&me).arg("unload").arg(file).arg(part.to_string()).status()?;
        if !status.success() {
            good = false;
            println!("plugin {part} FAILED after unloading: {status}");
        }
    }
    Ok(good)
}

/// Plays every plugin with random parameters, each series in a process of its own.
fn check_random(tries: &str, file: &Path) -> Result<bool> {
    let me = std::env::current_exe()?;
    let mut good = true;
    for part in 0..host::count(file)? {
        for seed in 1..=tries.parse::<u64>()? {
            let run = Command::new(&me).arg("play-random").arg(file).args([&part.to_string(), &seed.to_string(), "3"]).output()?;
            // The shell catches faults in the sound, so their text counts as well.
            let fault = String::from_utf8_lossy(&run.stderr).contains("panicked");
            if fault || !run.status.success() {
                good = false;
                println!("plugin {part}, seed {seed} FAILED: {}", run.status);
                let said = [run.stdout, run.stderr].concat();
                String::from_utf8_lossy(&said).lines().take(12).for_each(|l| println!("    {l}"));
            }
        }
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
        ["check-stack"] => check_stack("256", &bundled()),
        ["check-stack", kb] => check_stack(kb, &bundled()),
        ["check-stack", kb, file] => check_stack(kb, Path::new(file)),
        ["check-unload"] => check_unload(&bundled()),
        ["check-unload", file] => check_unload(Path::new(file)),
        ["unload", file, part] => host::check_unload(Path::new(file), part.parse().unwrap_or(0)),
        ["list-controls", file] => host::list(Path::new(file)),
        ["check-random"] => check_random("4", &bundled()),
        ["check-random", tries] => check_random(tries, &bundled()),
        ["check-random", tries, file] => check_random(tries, Path::new(file)),
        ["play-random", file, part, seed, rounds] => {
            let number = |t: &str| t.parse::<usize>().unwrap_or(1);
            host::check_random(Path::new(file), number(part), number(seed) as u64, number(rounds))
        }
        ["check-small", file, part, kb] => host::check_small(Path::new(file), part.parse().unwrap_or(0), kb.parse().unwrap_or(256) * 1024),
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
