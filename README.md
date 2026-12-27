<p align="center">
  <img src="https://raw.githubusercontent.com/virbicoin/vbc-stats/main/public/VBC.svg" alt="VirBiCoin Logo" width="120" height="120">
</p>

<h1 align="center">Open VirBiCoin</h1>

<p align="center">
  <strong>Rust Implementation of the VirBiCoin Protocol</strong>
</p>

<p align="center">
  <a href="https://www.virbicoin.com">
    <img src="https://img.shields.io/badge/Website-virbicoin.com-cyan?style=for-the-badge&logo=google-chrome&logoColor=white" alt="Website">
  </a>
  <a href="https://github.com/virbicoin/open-virbicoin/releases">
    <img src="https://img.shields.io/badge/Downloads-Releases-green?style=for-the-badge&logo=github&logoColor=white" alt="Releases">
  </a>
  <a href="https://discord.virbicoin.com">
    <img src="https://img.shields.io/badge/Discord-Join-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord">
  </a>
</p>

<p align="center">
  <a href="https://github.com/virbicoin/open-virbicoin/actions/workflows/release.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/virbicoin/open-virbicoin/release.yml?style=flat-square&label=CI" alt="CI">
  </a>
  <img src="https://img.shields.io/badge/Rust-1.75-orange?style=flat-square&logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square" alt="License: GPL-3.0">
</p>

---

`ovbc` is a fast Rust client for the **VirBiCoin** network — an
[OpenEthereum](https://github.com/openethereum/openethereum) fork that ships with
VirBiCoin built in. It is the Rust counterpart to
[go-virbicoin](https://github.com/virbicoin/go-virbicoin) (`gvbc`); the two are
not meant to run on the same machine at the same time.

Prebuilt binaries of every stable release are published at
https://github.com/virbicoin/open-virbicoin/releases/.

## Quick start

Download the `ovbc` binary for your platform from the
[Releases page](https://github.com/virbicoin/open-virbicoin/releases/latest), make
it executable, and run it — **no flags or config files required**:

```shell
./ovbc
```

Prebuilt binaries are available for:

| OS      | Architecture            | Archive                        |
| ------- | ----------------------- | ------------------------------ |
| Linux   | x86_64                  | `ovbc-linux-x86_64.tar.gz`     |
| Linux   | aarch64 (arm64)         | `ovbc-linux-aarch64.tar.gz`    |
| Windows | x86_64                  | `ovbc-windows-x86_64.zip`      |
| macOS   | x86_64 (Intel)          | `ovbc-darwin-x86_64.tar.gz`    |
| macOS   | aarch64 (Apple Silicon) | `ovbc-darwin-aarch64.tar.gz`   |

Each archive is published with a matching `.sha256` checksum file. The Linux
binaries run on Ubuntu 22.04, Debian 12 or newer distributions (they need glibc
2.34+ and the C++ runtime of GCC 12+).

There is no native Windows arm64 binary (the vintage dependency tree cannot
target it); on Windows on ARM, run `ovbc-windows-x86_64.zip` through the
built-in x64 emulation.

It connects to the VirBiCoin network (chainId 329) out of the box and exposes the
JSON-RPC endpoints on the standard VirBiCoin ports:

| Service   | Port  |
| --------- | ----- |
| HTTP-RPC  | 8329  |
| WebSocket | 8330  |
| P2P       | 28329 |

Once running, the node reports its client identity in the same shape as `gvbc`,
for example:

```
Ovbc/v3.3.18-stable/linux-amd64/rustc1.75.0
```

## Building the source

Building `ovbc` requires a Rust toolchain and a C/C++ compiler. The pinned
toolchain (Rust 1.75.0) is declared in [`rust-toolchain.toml`](rust-toolchain.toml)
and installed automatically by [rustup](https://rustup.rs/).

On Debian/Ubuntu, install the build dependencies:

```shell
sudo apt-get install -y build-essential pkg-config libudev-dev clang libclang-dev cmake
```

On macOS, install the Xcode Command Line Tools and CMake (both Intel and Apple
Silicon Macs are supported):

```shell
xcode-select --install
brew install cmake
```

On Windows, use Visual Studio 2022 with the C++ workload and CMake. The Windows
job in [`.github/workflows/release.yml`](.github/workflows/release.yml) shows the
exact setup (CMake 3.29 and `CMAKE_GENERATOR="Visual Studio 17 2022"`).

Then build the release binary with the `final` feature (which marks the build as
a `stable` release in the version string):

```shell
git clone https://github.com/virbicoin/open-virbicoin
cd open-virbicoin
cargo build --release --features final
```

This produces the `ovbc` executable in `./target/release`. Omit `--features
final` for a development (`unstable`) build.

## Running `ovbc`

Run the client directly; it joins VirBiCoin with no further configuration:

```shell
./target/release/ovbc
```

The data directory defaults to `~/.local/share/openvirbicoin` on Linux,
`~/Library/Application Support/OpenVirBiCoin` on macOS and
`%APPDATA%\OpenVirBiCoin` on Windows. A few common flags:

```shell
# Enable the HTTP JSON-RPC server on all interfaces
./ovbc --jsonrpc-interface all

# Use a custom data directory
./ovbc --base-path /path/to/data

# List all options
./ovbc --help
```

**Note: understand the security implications of exposing an HTTP/WS RPC interface
before enabling it on a public address.**

### VirBiCoin Testnet

`ovbc` also has the VirBiCoin Testnet built in (chain ID and network ID `3290`), a
public proof-of-work test network whose coins have no value. It uses Ethash and the
mainnet's block-reward schedule, with Petersburg and Istanbul active from block 1,000:

```shell
./ovbc --chain virbicoin-testnet
```

`--chain testnet` and `--chain vbc-testnet` are aliases (`testnet` no longer selects
Görli; use `--chain goerli` for that). In the same way, `--chain mainnet` selects VirBiCoin
(the default) and no longer Ethereum (use `--chain ethereum` for that). The testnet keeps its
chain data apart, in
`chains/virbicoin-testnet` under the base path, and starts from the same genesis block as
`gvbc --testnet`
(`0x653f32f8764deca7f0a4263f7cba4b6d5cb321a846e3af38b02b58610082c83c`). It uses the
mainnet's default ports, so pick other ones (`--port`, `--jsonrpc-port`, `--ws-port`) to
run both networks on one machine. There are no built-in testnet bootnodes yet: add a
testnet peer with `--bootnodes <enode>`. Public services:

* JSON-RPC endpoint: `https://testnet.virbicoin.com/rpc`
* Block explorer: https://testnet.virbicoin.com
* Faucet for test coins: https://testnet.virbicoin.com/faucet

## Release cycle

Versions follow the go-ethereum / go-virbicoin unstable/stable cycle. The version
track is encoded directly in the client version string (`-unstable` / `-stable`).

### Branch model

- `main` — Mainline development. Always `vX.Y.Z`, built as `unstable`.
- `dev` — Feature integration and verification.
- `release/X.Y` — Maintenance line. Stable release tags live here.

### Cycle

1. **Development**: `main` is `vX.Y.Z` and builds without `--features final`, so
   the client reports `Ovbc/vX.Y.Z-unstable/...`.
2. **Release**: finalize the version's entry in [`CHANGELOG.md`](CHANGELOG.md)
   on `main`, then `release/X.Y` takes the stable tag `vX.Y.Z`. The release
   workflow builds plain tags with `--features final`, so the published
   binaries report `Ovbc/vX.Y.Z-stable/...`.
3. **Post-release**: bump `main`'s patch number for the next development cycle
   (`main` stays `unstable`).

This flow is semi-automated by [`build/release.sh`](build/release.sh):

```shell
# Release main's version as a stable build on release/X.Y, then advance main
build/release.sh

# Print the steps without making any changes
build/release.sh --dry-run
```

The script changes nothing unless `main` is exactly `origin/main`, the tag
does not exist yet (locally or on GitHub), the version is the same in
`Cargo.toml` and `crates/util/version/Cargo.toml`, and the CHANGELOG entry is
final; a dry run warns about each check a real run would stop at. It signs its
commits and creates a signed, annotated tag (`git tag -s`), so git needs a GPG
key it can sign with. The tag and `release/X.Y` are pushed together, and
nothing is force-pushed: a published tag never moves.

The release binaries themselves are produced by the GitHub Actions workflow
([`.github/workflows/release.yml`](.github/workflows/release.yml)) when the
`vX.Y.Z` tag is pushed. The workflow first checks the tag and builds a release
only from a signed, annotated tag whose commit is on `main` or on the tag's
`release/X.Y` branch. Releases are created as drafts; review and publish them
from the Releases page.

## Testing

Some test suites load fixtures from the
[ethereum/tests](https://github.com/ethereum/tests) submodule (a large
checkout), and the `parity-rpc` tests embed them at compile time, so fetch the
submodule before running the whole suite:

```shell
git submodule update --init
```

Then run the tests with Cargo:

```shell
# All packages
cargo test --all

# A specific package
cargo test --package <spec>
```

## Contributing

See [CONTRIBUTING.md](.github/CONTRIBUTING.md). The repository ships git hooks
that run the same checks as CI before you commit (`cargo fmt --check`) and push
(`cargo check` and chain spec validation). Enable them once per clone:

```shell
git config core.hooksPath .githooks
```

## VirBiCoin ecosystem

| Project | Role |
| --- | --- |
| [virbicoin.com](https://www.virbicoin.com) | Official website and protocol docs |
| [go-virbicoin](https://github.com/virbicoin/go-virbicoin) | Main client (`gvbc`, Go implementation) |
| **open-virbicoin** | Rust client (`ovbc`, OpenEthereum fork) |
| [vbc-explorer](https://github.com/virbicoin/vbc-explorer) | Block explorer |
| [vbc-stats](https://github.com/virbicoin/vbc-stats) | Network statistics dashboard |
| [vbc-stats-api](https://github.com/virbicoin/vbc-stats-api) | Reporter agent that feeds `ovbc` nodes to VBC Stats (`ovbc` has no built-in ethstats reporter) |
| [vbc-pool](https://github.com/virbicoin/vbc-pool) | Mining pool |
| [vbc-rpc](https://github.com/virbicoin/vbc-rpc) | RPC node status page |
| [vbc-hash](https://github.com/virbicoin/vbc-hash) | Ethash implementation (C/Go bindings) |

## License

[GPL-3.0](LICENSE). `ovbc` is a fork of OpenEthereum; upstream library code is
LGPL-3.0 and the client code is GPL-3.0.
