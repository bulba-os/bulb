<p align="center"><img src="assets/banner.png" alt="BulbaOS bulb" width="100%"></p>

# bulb

Native package manager for BulbaOS. One binary, no AUR helpers, no shell-at-root.

## Features

- deterministic `.bulb`: sorted entries, `mtime=0`, zstd-22
- BLAKE3 on every source and file; ed25519-signed repo index
- preflight before any write; temp+rename; per-package cleanup on failure
- typo-tolerant search: Jaro-Winkler + Damerau-Levenshtein, keyboard layout aware
- recipes in TOML with `bwrap` sandbox, no network during build
- SBOM + lockfile per package; `[[subpackage]]` split
- local import: `.deb`, `.rpm`, `.pkg.tar.*`, `.apk`

## Install

```sh
cargo build --release
install -Dm755 target/release/bulb /usr/bin/bulb
install -Dm755 target/release/bulb-dev /usr/bin/bulb-dev
```

## Usage

```sh
bulb search jq
bulb install jq
bulb install ./pkg.deb
bulb-dev new ./my-pkg --name my-pkg --version 1.0.0
bulb-dev validate ./my-pkg
bulb-dev build ./my-pkg/recipe.toml --out repo/x86_64 --cache .cache
bulb-dev repo-add --key key repo/x86_64 repo/x86_64/*.bulb
```

## Security

No `yay`, no `paru`, no arbitrary `PKGBUILD`. `PKGBUILD` is a remote shell; bulb never executes it. Install scripts from foreign packages are not run. Build commands run unprivileged inside a user namespace without network.

See [SECURITY.md](docs/SECURITY.md) once the security audit lands.

## License

MIT. `.bulb` format is open; the repository index format is documented in `docs/`.
