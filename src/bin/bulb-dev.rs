use anyhow::Result;
use bulb_core::{pkg, repo};
use std::path::PathBuf;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let bin = "bulb-dev";
    match args.first().map(|s| s.as_str()) {
        Some("pack") => {
            let mut stage = None;
            let mut meta = None;
            let mut out = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--stage" => {
                        stage = Some(PathBuf::from(&args[i + 1]));
                        i += 2;
                    }
                    "--meta" => {
                        meta = Some(PathBuf::from(&args[i + 1]));
                        i += 2;
                    }
                    "--out" | "-o" => {
                        out = Some(PathBuf::from(&args[i + 1]));
                        i += 2;
                    }
                    _ => anyhow::bail!("unknown pack argument: {}", args[i]),
                }
            }
            let stage = stage.ok_or_else(|| anyhow::anyhow!("--stage is required"))?;
            let meta = meta.ok_or_else(|| anyhow::anyhow!("--meta is required"))?;
            let out = out.ok_or_else(|| anyhow::anyhow!("--out is required"))?;
            let m = pkg::write_package(&stage, &meta, &out)?;
            println!("{} {}\n{}", m.name, m.version, out.display());
        }
        Some("keygen") => {
            let path = args.get(1).ok_or_else(|| anyhow::anyhow!("usage: {bin} keygen <secret>"))?;
            let pubkey = repo::keygen(PathBuf::from(path).as_path())?;
            println!("{pubkey}");
        }
        Some("repo-add") => {
            let mut key = None;
            let mut dir = None;
            let mut pkgs = Vec::new();
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--key" => {
                        key = Some(PathBuf::from(&args[i + 1]));
                        i += 2;
                    }
                    _ if dir.is_none() => {
                        dir = Some(PathBuf::from(&args[i]));
                        i += 1;
                    }
                    _ => {
                        pkgs.push(PathBuf::from(&args[i]));
                        i += 1;
                    }
                }
            }
            let key = key.ok_or_else(|| anyhow::anyhow!("--key is required"))?;
            let dir = dir.ok_or_else(|| anyhow::anyhow!("repo dir is required"))?;
            let n = repo::repo_add(&dir, &key, &pkgs)?;
            println!("indexed {n} package(s) in {}", dir.display());
        }
        Some("convert") => {
            let mut input = None;
            let mut out = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "-o" | "--out" => {
                        out = Some(PathBuf::from(&args[i + 1]));
                        i += 2;
                    }
                    _ if input.is_none() => {
                        input = Some(PathBuf::from(&args[i]));
                        i += 1;
                    }
                    _ => anyhow::bail!("unknown convert argument: {}", args[i]),
                }
            }
            let input = input.ok_or_else(|| anyhow::anyhow!("usage: {bin} convert <pkg> [-o out.bulb]"))?;
            let out = out.unwrap_or_else(|| input.with_extension("bulb"));
            let m = bulb_core::convert::convert(&input, &out)?;
            println!("{} {} -> {}", m.name, m.version, out.display());
        }
        Some("hash") => {
            let path = args.get(1).ok_or_else(|| anyhow::anyhow!("usage: {bin} hash <file>"))?;
            let (hash, size) = bulb_core::util::sha256_file(std::path::Path::new(path))?;
            println!("{hash}  {size}  {path}");
        }
        Some("build") | Some("build-all") => {
            let all = args[0] == "build-all";
            let mut root = None;
            let mut out = None;
            let mut cache = None;
            let mut toolchain = None;
            let mut jobs = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            let mut no_sandbox = false;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--out" | "-o" => {
                        out = Some(PathBuf::from(&args[i + 1]));
                        i += 2;
                    }
                    "--cache" => {
                        cache = Some(PathBuf::from(&args[i + 1]));
                        i += 2;
                    }
                    "--toolchain" => {
                        toolchain = Some(PathBuf::from(&args[i + 1]));
                        i += 2;
                    }
                    "--jobs" | "-j" => {
                        jobs = args[i + 1].parse().map_err(|_| anyhow::anyhow!("--jobs needs a number"))?;
                        i += 2;
                    }
                    "--no-sandbox" => {
                        no_sandbox = true;
                        i += 1;
                    }
                    _ if root.is_none() => {
                        root = Some(PathBuf::from(&args[i]));
                        i += 1;
                    }
                    _ => anyhow::bail!("unknown build argument: {}", args[i]),
                }
            }
            let root = root.ok_or_else(|| anyhow::anyhow!("usage: {bin} build <recipe.toml|recipes-dir> --out <dir>"))?;
            let out = out.ok_or_else(|| anyhow::anyhow!("--out is required"))?;
            let cache = cache.unwrap_or_else(|| std::env::temp_dir().join("bulb-cache"));
            if all || root.is_dir() {
                for p in bulb_core::recipe::build_all(&root, &out, &cache, jobs, toolchain.as_deref(), no_sandbox)? {
                    println!("{}", p.display());
                }
            } else {
                println!("{}", bulb_core::recipe::build_recipe(&root, &out, &cache, jobs, toolchain.as_deref(), no_sandbox)?.display());
            }
        }
        _ => {
            println!(
                "{bin} {}\n\
                 usage: {bin} pack --stage <dir> --meta <json> --out <bullet.bulb>\n\
                 \x20      {bin} keygen <secret-key>\n\
                 \x20      {bin} repo-add --key <secret-key> <repo-dir> <pkg.bulb...>\n\
                 \x20      {bin} convert <deb|rpm|pkg.tar.zst|apk> [-o out.bulb]",
                bulb_core::VERSION
            );
            std::process::exit(2);
        }
    }
    Ok(())
}
