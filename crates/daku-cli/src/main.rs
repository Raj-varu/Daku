//! Daku CLI — `daku build <file.daku>` and `daku run <file.daku>`
//! Authored by Raj Varu.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "daku",
    version = "0.1.0",
    author = "Raj Varu",
    about = "Daku — Experimental Rust-based AOT backend language with JavaScript/TypeScript-inspired syntax"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a .daku file into a standalone native executable
    Build {
        /// Path to the .daku source file
        file: PathBuf,
        /// Output executable path (defaults to `<out_dir>/<name>.exe`)
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Target platform (e.g. linux-x64, linux-arm64, macos-arm64, macos-x64, windows-x64)
        #[arg(short, long)]
        target: Option<String>,
        /// Emit debug symbols (e.g. .pdb on Windows)
        #[arg(long)]
        debug: bool,
    },
    /// Compile and immediately run a .daku file natively (cached in .daku/cache/)
    Run {
        /// Path to the .daku source file
        file: PathBuf,
    },
    /// Remove cached binaries (.daku/cache/) and build output directory (dist/)
    Clean,
    /// Discover and run all *_test.daku files in a directory (like `go test`)
    Test {
        /// Directory to search for *_test.daku files
        #[arg(default_value = "examples")]
        dir: PathBuf,
    },
    /// Initialize a new Daku project (`daku.config` + `main.daku`)
    Init {
        /// Project directory (defaults to current directory)
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
    /// Install a package into `daku_modules/` and record it in `daku.config`
    Add {
        /// Package name or local path to a .daku module
        package: String,
    },
    /// Automatically convert an existing Node.js / npm project into a native Daku project
    Migrate {
        /// Path to the Node.js project directory
        #[arg(default_value = ".")]
        dir: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Commands::Build {
            file,
            output,
            target,
            debug,
        } => {
            let cfg = read_daku_build_config();
            let out = output.unwrap_or_else(|| {
                default_output_path_for_target(&file, target.as_deref(), &cfg.out_dir)
            });
            let emit_debug = debug || cfg.debug_symbols;
            match build_daku(&file, &out, target.as_deref(), emit_debug) {
                Ok(()) => {
                    println!("Built native artifact: {}", out.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Run { file } => {
            let out = cache_output_path(&file);
            if let Err(e) = build_daku(&file, &out, None, false) {
                eprintln!("Error: {e}");
                return ExitCode::FAILURE;
            }
            let exe_to_run = fs::canonicalize(&out).unwrap_or_else(|_| out.clone());
            let status = Command::new(&exe_to_run).status();
            match status {
                Ok(s) if s.success() => ExitCode::SUCCESS,
                Ok(s) => ExitCode::from(s.code().unwrap_or(1) as u8),
                Err(e) => {
                    eprintln!("Failed to execute {}: {e}", out.display());
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Clean => cmd_clean(),
        Commands::Test { dir } => run_tests(&dir),
        Commands::Init { dir } => cmd_init(&dir),
        Commands::Add { package } => cmd_add(&package),
        Commands::Migrate { dir } => cmd_migrate(&dir),
    }
}

fn cmd_init(dir: &Path) -> ExitCode {
    if let Err(e) = fs::create_dir_all(dir.join("daku_modules")) {
        eprintln!("Failed to create project directory: {e}");
        return ExitCode::FAILURE;
    }
    let name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| *s != ".")
        .unwrap_or("my-daku-app");
    let config = format!(
        "# Daku Project Configuration\nname = \"{name}\"\nversion = \"0.1.0\"\ngpu = \"auto\"\nout_dir = \"dist\"\ndebug_symbols = false\n\n[dependencies]\n"
    );
    let _ = fs::write(dir.join("daku.config"), config);
    let gitignore_path = dir.join(".gitignore");
    if !gitignore_path.exists() {
        let _ = fs::write(&gitignore_path, ".daku/\ndist/\n*.pdb\n");
    }
    let main_path = dir.join("main.daku");
    if !main_path.exists() {
        let _ = fs::write(
            &main_path,
            "// Welcome to Daku!\nprint(\"Hello from Daku!\");\n",
        );
    }
    println!("Initialized Daku project '{name}' (daku.config + main.daku + daku_modules/)");
    ExitCode::SUCCESS
}

fn cmd_add(package: &str) -> ExitCode {
    let modules_dir = PathBuf::from("daku_modules");
    let _ = fs::create_dir_all(&modules_dir);

    let src_path = Path::new(package);
    let pkg_name = if src_path.exists() {
        let stem = src_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("pkg")
            .to_string();
        let pkg_dir = modules_dir.join(&stem);
        let _ = fs::create_dir_all(&pkg_dir);
        let _ = fs::copy(src_path, pkg_dir.join("index.daku"));
        stem
    } else {
        let pkg_dir = modules_dir.join(package);
        let _ = fs::create_dir_all(&pkg_dir);
        let stub = format!(
            "// Daku package: {package}\nexport function info() {{\n    return \"{package}@latest\";\n}}\n"
        );
        let _ = fs::write(pkg_dir.join("index.daku"), stub);
        package.to_string()
    };

    let cfg_path = PathBuf::from("daku.config");
    let mut cfg = fs::read_to_string(&cfg_path)
        .unwrap_or_else(|_| "gpu = \"auto\"\n\n[dependencies]\n".to_string());
    if !cfg.contains("[dependencies]") {
        cfg.push_str("\n[dependencies]\n");
    }
    let entry = format!("{pkg_name} = \"latest\"\n");
    if !cfg.contains(&format!("{pkg_name} =")) {
        cfg.push_str(&entry);
        let _ = fs::write(&cfg_path, cfg);
    }
    println!("Added package '{pkg_name}' to daku_modules/ and daku.config");
    ExitCode::SUCCESS
}

fn cmd_migrate(dir: &Path) -> ExitCode {
    if !dir.exists() {
        eprintln!("Directory not found: {}", dir.display());
        return ExitCode::FAILURE;
    }
    let _ = fs::create_dir_all(dir.join("daku_modules"));

    // 1. Convert package.json -> daku.config
    let pkg_json = dir.join("package.json");
    let mut cfg = String::from("# Auto-migrated from Node.js package.json to Daku\ngpu = \"auto\"\n");
    if let Ok(content) = fs::read_to_string(&pkg_json) {
        for line in content.lines() {
            let t = line.trim();
            if t.starts_with("\"name\"") || t.starts_with("\"version\"") {
                let clean = t.trim_end_matches(',').replace(':', " =");
                cfg.push_str(&clean.replace('"', ""));
                cfg.push('\n');
            }
        }
    }
    cfg.push_str("\n[dependencies]\n");
    let _ = fs::write(dir.join("daku.config"), cfg);

    // 2. Transpile all .js / .ts files in directory -> .daku
    let mut converted = 0usize;
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
            if ext == "js" || ext == "ts" {
                if let Ok(src) = fs::read_to_string(&p) {
                    let mut out_lines = Vec::new();
                    for line in src.lines() {
                        let t = line.trim();
                        // Strip Node.js built-in requires (built natively into Daku!)
                        if t.contains("require(\"express\")")
                            || t.contains("require('express')")
                            || t.contains("require(\"fs\")")
                            || t.contains("require('fs')")
                            || t.contains("require(\"http\")")
                            || t.contains("require('http')")
                        {
                            continue;
                        }
                        let transformed = line
                            .replace("express()", "Daku.app()")
                            .replace(".js\"", ".daku\"")
                            .replace(".js'", ".daku'")
                            .replace(".ts\"", ".daku\"")
                            .replace(".ts'", ".daku'");
                        out_lines.push(transformed);
                    }
                    let daku_path = p.with_extension("daku");
                    let _ = fs::write(&daku_path, out_lines.join("\n") + "\n");
                    println!("Migrated {} -> {}", p.display(), daku_path.display());
                    converted += 1;
                }
            }
        }
    }

    println!("Migration complete! Converted {converted} file(s) and generated daku.config.");
    ExitCode::SUCCESS
}

fn run_tests(dir: &Path) -> ExitCode {
    let Ok(entries) = fs::read_dir(dir) else {
        eprintln!("Failed to read test directory: {}", dir.display());
        return ExitCode::FAILURE;
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.ends_with("_test.daku"))
                .unwrap_or(false)
        })
        .collect();
    files.sort();

    let mut passed = 0usize;
    let mut failed = 0usize;
    for f in &files {
        let start = std::time::Instant::now();
        let out = cache_output_path(f);
        match build_daku(f, &out, None, false) {
            Ok(()) => {
                let ok = Command::new(&out)
                    .stdout(std::process::Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                let ms = start.elapsed().as_millis();
                if ok {
                    println!("PASS  {} ({ms} ms)", f.display());
                    passed += 1;
                } else {
                    println!("FAIL  {} ({ms} ms)", f.display());
                    failed += 1;
                }
            }
            Err(e) => {
                println!("FAIL  {} ({e})", f.display());
                failed += 1;
            }
        }
    }
    println!("\nDaku Test Summary: {passed} passed, {failed} failed");
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

struct DakuBuildConfig {
    out_dir: PathBuf,
    debug_symbols: bool,
}

fn read_daku_build_config() -> DakuBuildConfig {
    let mut cfg = DakuBuildConfig {
        out_dir: PathBuf::from("dist"),
        debug_symbols: false,
    };
    if let Ok(text) = fs::read_to_string("daku.config") {
        for line in text.lines() {
            let trimmed = line.split('#').next().unwrap_or("").trim();
            if let Some((k, v)) = trimmed.split_once('=') {
                let key = k.trim();
                let val = v.trim().trim_matches('"').trim_matches('\'');
                match key {
                    "out_dir" if !val.is_empty() => cfg.out_dir = PathBuf::from(val),
                    "debug_symbols" => cfg.debug_symbols = val.eq_ignore_ascii_case("true"),
                    _ => {}
                }
            }
        }
    }
    cfg
}

fn cmd_clean() -> ExitCode {
    let cfg = read_daku_build_config();
    let cache_dir = PathBuf::from(".daku").join("cache");
    let mut removed = Vec::new();
    for dir in [&cache_dir, &cfg.out_dir] {
        if dir.exists() {
            if let Err(e) = fs::remove_dir_all(dir) {
                eprintln!("Failed to remove {}: {e}", dir.display());
                return ExitCode::FAILURE;
            }
            removed.push(dir.display().to_string());
        }
    }
    if removed.is_empty() {
        println!("Nothing to clean.");
    } else {
        println!("Cleaned: {}", removed.join(", "));
    }
    ExitCode::SUCCESS
}

fn cache_output_path(input: &Path) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let ext = if cfg!(windows) { "exe" } else { "" };
    let mut out = PathBuf::from(".daku").join("cache").join(stem.as_ref());
    if !ext.is_empty() {
        out.set_extension(ext);
    }
    out
}

fn default_output_path(input: &Path, out_dir: &Path) -> PathBuf {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let ext = if cfg!(windows) { "exe" } else { "" };
    let mut out = out_dir.join(stem.as_ref());
    if !ext.is_empty() {
        out.set_extension(ext);
    }
    out
}

fn resolve_input_path(input: &Path) -> PathBuf {
    if !input.exists() && input.extension().is_none() {
        let with_ext = input.with_extension("daku");
        if with_ext.exists() {
            return with_ext;
        }
    }
    input.to_path_buf()
}

fn resolve_target_triple(target: &str) -> &str {
    match target.to_ascii_lowercase().as_str() {
        "linux-x64" | "linux" => "x86_64-unknown-linux-gnu",
        "linux-arm64" => "aarch64-unknown-linux-gnu",
        "macos-arm64" | "macos" => "aarch64-apple-darwin",
        "macos-x64" => "x86_64-apple-darwin",
        "windows-x64" | "windows" => "x86_64-pc-windows-msvc",
        _ => target,
    }
}

fn default_output_path_for_target(input: &Path, target: Option<&str>, out_dir: &Path) -> PathBuf {
    let Some(t) = target else {
        return default_output_path(input, out_dir);
    };
    let triple = resolve_target_triple(t);
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let mut out = out_dir.join(format!("{stem}-{t}"));
    if triple.contains("windows") {
        out.set_extension("exe");
    } else {
        out.set_extension("o");
    }
    out
}

fn build_daku(input: &Path, output: &Path, target: Option<&str>, debug_symbols: bool) -> Result<(), String> {
    if let Some(parent) = output.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create output directory {}: {e}", parent.display()))?;
        }
    }
    let resolved = resolve_input_path(input);
    let mut program = daku_frontend::parse_and_lower_file(&resolved)
        .map_err(|e| format!("Frontend error: {e}"))?;

    let _opt_stats = daku_opt::optimize(&mut program);

    let triple = target.map(resolve_target_triple);
    let obj_bytes = daku_codegen::compile_to_object_for_target(&program, triple)
        .map_err(|e| format!("Codegen error: {e}"))?;

    // Cross-target emission (e.g. Linux ELF / macOS Mach-O from Windows)
    if let Some(t) = triple {
        let is_host_win = cfg!(windows) && t.contains("windows");
        let is_host_linux = cfg!(target_os = "linux") && t.contains("linux");
        let is_host_mac = cfg!(target_os = "macos") && t.contains("apple");
        if !(is_host_win || is_host_linux || is_host_mac) {
            fs::write(output, &obj_bytes)
                .map_err(|e| format!("Failed to write cross-target object: {e}"))?;
            println!(
                "Cross-compiled native object for target `{t}` ({} bytes)",
                obj_bytes.len()
            );
            return Ok(());
        }
    }

    let obj_path = output.with_extension(if cfg!(windows) { "obj" } else { "o" });
    fs::write(&obj_path, &obj_bytes)
        .map_err(|e| format!("Failed to write object file: {e}"))?;

    // Locate daku_runtime static library next to the daku CLI executable
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let runtime_lib = if cfg!(windows) {
        exe_dir.join("daku_runtime.lib")
    } else {
        exe_dir.join("libdaku_runtime.a")
    };

    // Use a tiny Rust shim compiled by `rustc` to link `daku_main` + `daku_runtime` cleanly
    // with zero manual system-library hunting across Windows/Linux/macOS.
    let shim_path = output.with_extension("daku_entry.rs");
    let shim_code = r#"
unsafe extern "C" {
    fn daku_main() -> i32;
}
fn main() {
    let code = unsafe { daku_main() };
    std::process::exit(code);
}
"#;
    fs::write(&shim_path, shim_code)
        .map_err(|e| format!("Failed to write entry shim: {e}"))?;

    let mut cmd = Command::new("rustc");
    cmd.arg(&shim_path)
        .arg("--crate-name")
        .arg("daku_app")
        .arg("-O")
        .arg("-o")
        .arg(output)
        .arg("-C")
        .arg(format!("link-arg={}", obj_path.display()));

    if runtime_lib.exists() {
        cmd.arg("-C")
            .arg(format!("link-arg={}", runtime_lib.display()));
    } else {
        // Fallback: link via -l daku_runtime from exe_dir
        cmd.arg("-L")
            .arg(format!("native={}", exe_dir.display()))
            .arg("-l")
            .arg("static=daku_runtime");
    }

    if debug_symbols {
        cmd.arg("-g");
    } else {
        cmd.arg("-C").arg("strip=symbols");
        #[cfg(windows)]
        cmd.arg("-C").arg("link-arg=/DEBUG:NONE");
    }

    #[cfg(windows)]
    for lib in [
        "d3d12",
        "dxgi",
        "d3dcompiler",
        "opengl32",
        "gdi32",
        "user32",
        "ole32",
        "oleaut32",
        "propsys",
        "runtimeobject",
    ] {
        cmd.arg("-l").arg(lib);
    }

    let status = cmd
        .status()
        .map_err(|e| format!("Failed to invoke rustc linker: {e}"))?;

    let _ = fs::remove_file(&obj_path);
    let _ = fs::remove_file(&shim_path);

    if !status.success() {
        return Err("Native linking failed".into());
    }

    Ok(())
}
