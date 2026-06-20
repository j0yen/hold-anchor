# hold-anchor

`hold-anchor` points every crate in the wintermute fleet at one shared `CARGO_TARGET_DIR`, by writing `build.target-dir` into `<root>/.cargo/config.toml`. Build a dependency once in any crate, and every other crate reuses it.

## Why it exists

A fleet of separate crates means a fleet of separate `target/` directories. Each one recompiles `serde`, `clap`, `tokio` from scratch — the same dependencies, built over and over, taking disk and time that nobody chose to spend. Cargo already supports a fix: a shared target directory, where one build of a dependency is reused everywhere. `hold-anchor` is the small tool that sets it up correctly, verifies it actually took effect, and reports its state — instead of leaving you to hand-edit `.cargo/config.toml` and hope.

## Install

```sh
git clone https://github.com/j0yen/hold-anchor.git
cd hold-anchor
cargo install --path .
```

Requires `cargo` / `rustc 1.85+`. Installs the `hold-anchor` binary to `~/.cargo/bin/`.

## Quickstart

```sh
# Anchor the fleet root (default ~/wintermute) to a shared hold dir
hold-anchor apply

# See whether a root is anchored, where the hold dir is, and its size
hold-anchor status

# Remove the key (leaves the hold dir's contents in place)
hold-anchor unset
```

`apply` writes (or merges) `build.target-dir` into `<root>/.cargo/config.toml`, pointing at `<root>/.hold/target` by default. It then verifies the result with `cargo metadata` from a throwaway crate under the root — confirming cargo's *effective* target dir is the one it just set, not just that the file was written. Override the location with `--hold <dir>`; overwrite a conflicting existing value with `--force`.

## Subcommands

| Command | What it does |
|---|---|
| `apply` | Create or merge `build.target-dir` into `<root>/.cargo/config.toml`, then verify cargo honors it. `--hold <dir>` sets a custom hold path, `--force` overwrites a conflicting value, `--survey <json>` prints a concurrency caveat from a hold-survey file. |
| `status` | Read-only report: whether the root is anchored, the config path, the hold path and its size, and the verify result. |
| `unset` | Remove the `build.target-dir` key. Does not delete the hold directory's contents. |

`--root <dir>` overrides the fleet root on any subcommand (default `~/wintermute`).

## The concurrency caveat

A shared target directory serializes concurrent cargo builds against the same package — cargo locks the target dir per package. `apply --survey <hold-survey.json>` reads a concurrency estimate and prints the caveat scaled to it, so the tradeoff is stated rather than discovered later.

## Where it fits

Part of the `hold-*` family that manages the wintermute fleet's shared Cargo build target. `hold-anchor` establishes the anchor; its siblings survey and maintain what lives under it.

## Status

Three subcommands — `apply`, `status`, `unset` — with `cargo metadata` verification on apply. Each acceptance criterion has a matching integration test under `tests/`.

## License

MIT OR Apache-2.0, at your option.
