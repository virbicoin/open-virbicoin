# Security Policy

`ovbc`, the Rust client in this repository, is consensus-critical software for
the VirBiCoin network (chain ID 329). It is an
[OpenEthereum](https://github.com/openethereum/openethereum) fork (upstream
archived in 2022) and the Rust counterpart to the Go client
[`gvbc`](https://github.com/virbicoin/go-virbicoin). A single node-level bug can
halt the chain, split it, corrupt state, or expose user funds. We take security
reports seriously and ask that you disclose them to us **privately** so a fix
can ship before the problem becomes public.

## Supported Versions

Security fixes are released against the latest published version. Always run the
[most recent release](https://github.com/virbicoin/open-virbicoin/releases/latest).

| Version                 | Supported          |
| ----------------------- | ------------------ |
| Latest `v3.3.x` release | :white_check_mark: |
| Older releases          | :x:                |

`ovbc` and `gvbc` implement the same chain, so a consensus-affecting fix is
normally released for both clients together. Note that OpenEthereum is archived
upstream and does not provide security support; report issues here, not to the
upstream project.

## Reporting a Vulnerability

**Do not open a public issue, pull request, or discussion for a security
problem, and do not disclose it in chat or on social media before a fix is
available.** Public disclosure of a consensus or networking bug puts the whole
network and its users at risk.

Report privately through either channel:

1. **GitHub Security Advisories (preferred).** Open the repository's
   [**Security** tab → **Report a vulnerability**](https://github.com/virbicoin/open-virbicoin/security/advisories/new).
   This creates a private advisory visible only to you and the maintainers,
   where we can discuss the issue, develop a fix, and later publish a
   coordinated advisory.
2. **Email.** If you cannot use GitHub, write to
   [security@virbicoin.com](mailto:security@virbicoin.com). The project does
   not publish a PGP key, so email is not end-to-end encrypted: for details
   that must stay confidential, use the GitHub channel above or ask in your
   first message for another way to send them.

Please include as much of the following as you can:

- the client version (`ovbc --version`), OS, and architecture;
- a description of the issue and its security impact (chain halt, consensus
  split, state corruption, remote crash, key or fund exposure, …);
- the affected component (chainspec / engine, EVM, state DB, networking, RPC,
  key handling, …);
- steps, a script, or a test case that reproduces it; and
- any suggested fix or mitigation.

### What to expect

- We aim to acknowledge a report within a few business days.
- We will confirm the issue, agree on a severity and a disclosure timeline with
  you, and keep you updated while a fix is prepared.
- With your consent we will credit you in the published advisory. There is no
  paid bug bounty at this time.

## Especially sensitive areas

Because this is a blockchain client, the following classes of bug are the
highest priority and must always be reported privately rather than filed in the
open:

- **Consensus / validation** — anything that could make nodes disagree on the
  canonical chain: the Ethash engine and block-reward schedule, difficulty
  calculation and the Miche difficulty-bomb removal, the EIP-2124 fork ID, and
  the VirBiCoin chainspec
  (`crates/ethcore/res/chainspec/virbicoin.json`). These must stay in lock-step
  with `gvbc`; a divergence is a chain split. The cross-client agreement is
  guarded by the `ethereum::tests::virbicoin_*` unit tests in `ethcore`.
- **Cryptography** — signing and key storage (`crates/accounts`, `ethkey`,
  `ethstore`) and the secp256k1 and hashing code, including the vendored
  `patches/` crates.
- **Networking / remotely triggerable** — the devp2p stack (`crates/net`) and
  any JSON-RPC path reachable by a remote peer or caller, including panics,
  crashes, and resource-exhaustion (DoS) vectors.

## Audits

Neither the inherited OpenEthereum code nor the VirBiCoin-specific changes
(chainspec, ports, data directory, version and branding) have been
independently audited for VirBiCoin. Historical OpenEthereum/Parity audits are
not bundled in this repository. Review the code yourself before relying on it.
