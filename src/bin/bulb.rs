use anyhow::Result;
use bulb_core::{db, install::Installer, repo, search};
use std::path::PathBuf;

fn help() {
    println!(
        "bulb {}\n\
         usage: bulb <package>        search and install (like paru)\n\
         \x20      bulb install <pkg> install packages\n\
         \x20      bulb remove <pkg>  remove packages\n\
         \x20      bulb search <query> search the repository\n\
         \x20      bulb info <pkg>     package details\n\
         \x20      bulb list           installed packages\n\
         \x20      bulb sync           refresh repo indexes\n\
         \x20      bulb verify         verify installed files\n\
         \x20      bulb owns <path>    which package owns a file\n\
         \x20      bulb files <pkg>    files of a package\n\
         \x20      bulb tui            full-screen browser\n\
         options: --root <dir> --insecure",
        bulb_core::VERSION
    );
}

fn main() -> Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut root = PathBuf::from("/");
    let mut insecure = false;
    let mut dry_run = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--root" => {
                if i + 1 >= args.len() {
                    anyhow::bail!("--root needs a directory");
                }
                root = PathBuf::from(&args[i + 1]);
                args.drain(i..=i + 1);
            }
            "--insecure" => {
                insecure = true;
                args.remove(i);
            }
            "--dry-run" | "-p" => {
                dry_run = true;
                args.remove(i);
            }
            "-h" | "--help" => {
                help();
                return Ok(());
            }
            "-V" | "--version" | "version" => {
                println!("bulb {}", bulb_core::VERSION);
                return Ok(());
            }
            _ => i += 1,
        }
    }

    if args.is_empty() {
        if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
            return bulb_core::tui::run(&root, insecure);
        }
        help();
        return Ok(());
    }

    let (repos, entries) = repo::all(&root)?;
    let state = db::load(&root)?;
    let cmd = args[0].as_str();
    let rest = &args[1..];
    match cmd {
        "help" => help(),
        "install" | "add" | "-S" => {
            if rest.is_empty() {
                anyhow::bail!("usage: bulb install <package...>");
            }
            let mut inst = Installer::new(&root, &entries, &repos, insecure)?;
            let plan = inst.plan(rest)?;
            if plan.is_empty() {
                println!("already up to date");
                return Ok(());
            }
            for p in &plan {
                println!("  {} {}", p.meta.name, p.meta.version);
            }
            if dry_run {
                return Ok(());
            }
            let t = std::time::Instant::now();
            let done = inst.install(rest, true)?;
            println!("installed {} package(s) in {:.0} ms", done.len(), t.elapsed().as_secs_f64() * 1000.0);
        }
        "remove" | "rm" | "-R" => {
            if rest.is_empty() {
                anyhow::bail!("usage: bulb remove <package...>");
            }
            let mut inst = Installer::new(&root, &entries, &repos, insecure)?;
            let gone = inst.remove(rest)?;
            println!("removed {}", gone.join(", "));
        }
        "search" | "find" | "-Ss" => {
            let q = rest.join(" ");
            let hits = search::search(&entries, &state, &q);
            if hits.is_empty() {
                println!("no matches for {q}");
                return Ok(());
            }
            for h in hits {
                let mark = if h.installed { "●" } else { " " };
                println!(
                    "{mark} {:<28} {:<14} {}",
                    h.entry.meta.name, h.entry.meta.version, h.entry.meta.desc
                );
            }
        }
        "info" => {
            let q = rest.first().map(|s| s.as_str()).unwrap_or("");
            let hits = search::search(&entries, &state, q);
            if let Some(h) = search::exact(&hits, q).or_else(|| hits.first()) {
                println!("{} {}", h.entry.meta.name, h.entry.meta.version);
                println!("{}", h.entry.meta.desc);
                if !h.entry.meta.deps.is_empty() {
                    println!("depends: {}", h.entry.meta.deps.join(", "));
                }
                println!("file: {} ({})", h.entry.file, bulb_core::util::fmt_size(h.entry.size));
            } else {
                println!("not found: {q}");
            }
        }
        "list" | "ls" => {
            for (name, inst) in &state.packages {
                println!("{name} {}", inst.meta.version);
            }
        }
        "sync" | "-Sy" => {
            let (repos, entries) = repo::all(&root)?;
            println!("{} repo(s), {} package(s)", repos.len(), entries.len());
        }
        "verify" => {
            let inst = Installer::new(&root, &entries, &repos, insecure)?;
            let (bad, total) = inst.verify()?;
            if bad == 0 {
                println!("verified {total} file(s), all good");
            } else {
                println!("{bad} of {total} file(s) failed verification");
                std::process::exit(1);
            }
        }
        "owns" => {
            let path = rest.first().map(|s| s.trim_start_matches('/')).unwrap_or("");
            let inst = Installer::new(&root, &entries, &repos, insecure)?;
            let owners = inst.owners();
            match owners.get(path) {
                Some(n) => println!("{n}"),
                None => {
                    println!("no owner for {path}");
                    std::process::exit(1);
                }
            }
        }
        "files" => {
            let name = rest.first().map(|s| s.as_str()).unwrap_or("");
            let inst = Installer::new(&root, &entries, &repos, insecure)?;
            for f in inst.files(name)? {
                println!("{f}");
            }
        }
        "adopt" => {
            let mut inst = Installer::new(&root, &entries, &repos, insecure)?;
            let n = inst.adopt(rest)?.len();
            println!("adopted {n} package(s)");
        }
        "tui" => bulb_core::tui::run(&root, insecure)?,
        "-Syu" | "update" => {
            println!("update is not wired to transactions yet");
        }
        _ if cmd.starts_with('-') => {
            help();
            std::process::exit(2);
        }
        _ => {
            // paru-style: `bulb discord` searches and installs the best match.
            let q = args.join(" ");
            let hits = search::search(&entries, &state, &q);
            if hits.is_empty() {
                println!("no matches for {q}");
                std::process::exit(1);
            }
            if let Some(h) = search::exact(&hits, &q) {
                if dry_run {
                    println!("would install {} {}", h.entry.meta.name, h.entry.meta.version);
                    return Ok(());
                }
                let mut inst = Installer::new(&root, &entries, &repos, insecure)?;
                let t = std::time::Instant::now();
                let done = inst.install(&[h.entry.meta.name.clone()], true)?;
                println!("installed {} package(s) in {:.0} ms", done.len(), t.elapsed().as_secs_f64() * 1000.0);
            } else if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                if bulb_core::tui::pick(&entries, &hits, &root, insecure)?.is_some() {
                    println!("installed");
                }
            } else {
                for h in hits {
                    println!("{} {}", h.entry.meta.name, h.entry.meta.version);
                }
                std::process::exit(2);
            }
        }
    }
    Ok(())
}
