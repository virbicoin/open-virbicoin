## OpenVirBiCoin (ovbc) v3.3.19 (unreleased)

Command line:
* **`--chain mainnet` now selects VirBiCoin**, and so does `chain = "mainnet"`
  in `config.toml`. It used to select Ethereum, although `testnet` has been the
  VirBiCoin Testnet since v3.3.15 and `gvbc --mainnet` is VirBiCoin. If you run
  Ovbc on Ethereum under this name, change it to `ethereum`. Without `--chain`,
  nothing changes: the default was and is VirBiCoin.

## OpenVirBiCoin (ovbc) v3.3.18

This release pairs with go-virbicoin v1.10.28. Consensus code is unchanged.

Mining:
* **A mining pool that missed new work is told again within about a minute.**
  With `--notify-work`, and with the built-in stratum server, Ovbc announced
  new work only once: when a new block or a transaction sent through the node
  itself arrived. If that one message was lost, the pool's miners stayed on an
  already mined block, and Ovbc said nothing more until the next block. When
  such a pool has most of the hash rate, there is no next block and the chain
  stands still. Now Ovbc makes new work, with a new timestamp and difficulty,
  whenever the last one is 60 seconds old, and announces it. Solutions of the
  work before it are still accepted.
* **The first work is announced within seconds after the start.** Before,
  Ovbc waited for the next block, so restarting the node did not help a chain
  that stood still.
* Pools that ask for work with `eth_getWork` do not need this change.
  go-virbicoin has the same fix in v1.10.28 and v1.9.46.

Release process:
* `build/release.sh` stops before changing anything when `main` is not
  exactly `origin/main` or the release tag already exists, locally or on
  GitHub. It no longer moves a tag or force-pushes: the tag is a signed,
  annotated tag (`git tag -s`) pushed together with `release/X.Y`
  (`--atomic`), and the commits it makes are signed.
* It deletes a stale draft release before the tag push starts the release
  workflow, not after it, and stops when the GitHub API answers with an
  error. The token reaches curl on stdin instead of on its command line.
* It also stops when the version differs between `Cargo.toml` and
  `crates/util/version/Cargo.toml`, when a third crate in `Cargo.lock` has
  the same version (the bump of `main` would rewrite it), on any argument
  other than `--dry-run`, and when merging `main` into `release/X.Y` fails,
  in which case it undoes the merge instead of leaving it half done.
* The release workflow builds a release only from a signed, annotated tag
  whose commit is on `main` or on the tag's `release/X.Y` branch; any other
  tag stops before the build. Only the job that creates the draft release has
  write access to the repository; the build jobs are read-only.
* Every workflow pins the actions it uses to a commit instead of a movable
  tag, and starts from a read-only token.

Tests:
* **Shared reward vectors for the Quiche fork.** The new test
  `ethereum::tests::virbicoin_quiche_reward_vectors` closes blocks just
  before, at and just after block 4,200,000 (8 to 7 VBC) with zero, one and
  two uncles, among them uncles mined before the fork and included after it,
  and compares the balance of the miner and of each uncle's miner to the wei
  with `crates/ethcore/res/virbicoin/quiche_reward_vectors.json`. It runs on
  the mainnet and on the testnet chainspec. The amounts in the file were
  computed from the written rule, not taken from a client, and the same file
  is tested by go-virbicoin (v1.10 and v1.9), vbc-pool and vbc-explorer; each
  test pins the file's SHA-256.
* The Check workflow runs the tests of the work notifications too.

## OpenVirBiCoin (ovbc) v3.3.17

No functional change from v3.3.15; only the version number is new. Ovbc and
go-virbicoin are released together with the same last digit, and
go-virbicoin's release is v1.10.27, so v3.3.16 is skipped.

Network:
* **Ovbc links Gvbc 1.10 and Gvbc 1.9 nodes.** go-virbicoin v1.10.27 speaks
  eth/66 and eth/67 and Gvbc 1.9.x speaks eth/64 and eth/65, so the two
  cannot peer with each other. Ovbc speaks eth/63 to eth/66, peers with both
  and passes blocks and transactions between them. On the public testnet
  (chain ID 3290), Gvbc v1.10.27-unstable and Ovbc have run side by side
  since 2026-12-12. Ovbc does not serve snap sync, which is why
  go-virbicoin v1.10 keeps `full` as its default sync mode.

## OpenVirBiCoin (ovbc) v3.3.15

Network:
* **Built-in VirBiCoin Testnet (chain ID 3290)**: `--chain virbicoin-testnet`,
  or its aliases `testnet` and `vbc-testnet`. The new chainspec
  (`virbicoin-testnet.json`) is the public testnet's: genesis block
  `0x653f32f8…82c83c`, Petersburg and Istanbul at block 1,000, and no
  built-in bootnodes yet (pass `--bootnodes`). Its fork ID matches
  go-virbicoin's `gvbc --testnet`; the tests
  `ethereum::tests::virbicoin_testnet_*` pin the genesis hash and the fork
  list. No change for the mainnet.
* **`--chain testnet` no longer selects Görli**; use `--chain goerli`.

RPC:
* **`eth_getTransactionReceipt` returns `null` until the transaction is
  mined**, as go-virbicoin does. For a transaction that was only in the
  node's pending block (one just sent through its own RPC goes there at
  once), Ovbc answered with a receipt whose `blockHash` and `blockNumber`
  were `null`, and clients that wait for a receipt failed on it: ethers v6
  `tx.wait()` throws "invalid value for value.blockHash". Receipts of mined
  transactions are unchanged.

## OpenVirBiCoin (ovbc) v3.3.14

Consensus:
* **Petersburg and Istanbul activate at Miche (block 6,300,000)**, the block
  that already steps the reward down and removes the difficulty bomb. They
  were placed at blocks 100,000,000 and 500,000,000 before, so they never
  activated. From Miche on, contracts can use `CHAINID` (EIP-1344) and
  `SELFBALANCE` (EIP-1884); `SLOAD`, `BALANCE` and `EXTCODEHASH` cost more
  gas (EIP-1884), calldata costs less (EIP-2028), the `alt_bn128`
  precompiles get cheaper (EIP-1108), the `BLAKE2F` precompile is added
  (EIP-152) and `SSTORE` gas follows EIP-2200 instead of EIP-1283. A
  contract whose fallback function reads storage with only the 2,300 gas
  stipend may run out of gas after Miche. The same change is in go-virbicoin
  v1.9.44.
* **Every node must run this release, or a later one, before block
  6,300,000.** v3.3.11 to v3.3.13 already know Miche, so their fork ID
  (EIP-2124) keeps matching until block 100,000,000; they do not drop off
  at the handshake. From 6,300,000 on they reject the first block with a
  transaction that the new rules process differently, and stay on a chain of
  their own.

Platforms and CI:
* The Check workflow now also runs the ethcore library tests
  (`cargo test --locked -p ethcore --lib`). They include the checks that the
  VirBiCoin fork IDs and the removal of the difficulty bomb at Miche match
  go-virbicoin, and need no `ethereum/tests` submodule.

Documentation:
* Add a security policy (`SECURITY.md`): report vulnerabilities privately
  through GitHub Security Advisories or to security@virbicoin.com.

## OpenVirBiCoin (ovbc) v3.3.13

Network:
* **Osaka bootnode moved** (`nodes` in the VirBiCoin chainspec). The Osaka
  bootnode now listens at 203.76.244.131 with a new node key; the entry
  shipped in v3.3.12 (203.76.245.157) is no longer in use. Same list as
  go-virbicoin v1.9.43. No consensus change: nodes that pass their own
  `--bootnodes` or reserved peers do not need this release; if their list
  has the old Osaka entry, replace it with
  `enode://5cbeac4421f1a882c73bbdfab43aa58980a780b317ec99837f28ba089bf2a2f775cc3a3769ababbffd48be6d81b172d91ae4b7303c3b2ee4f9611783d68524e7@203.76.244.131:28329`.

## OpenVirBiCoin (ovbc) v3.3.12

Network:
* **Mainnet bootnodes updated** (`nodes` in the VirBiCoin chainspec). The
  Oregon (8.231.239.110) and Mumbai (13.202.197.147) bootnodes were shut down
  and are replaced by a new bootnode in Osaka (203.76.245.157). Tokyo
  bootnode 1 is now listed only at its reserved IP 158.101.131.198; its old
  ephemeral IP 140.238.40.136 no longer answers. Same list as go-virbicoin
  v1.9.42. No consensus change: nodes that pass their own `--bootnodes` or
  reserved peers do not need this release.

## OpenVirBiCoin (ovbc) v3.3.11

Consensus:
* **The Miche fork (block 6,300,000) removes the difficulty bomb**
  (`bombDefuseTransition` in the VirBiCoin chainspec), together with
  go-virbicoin. Left in place, the bomb (delayed by 5,000,000 blocks) would
  slow the chain from about block 7,400,000 and keep it from reaching the
  Celestia fork at 10,500,000. Before Miche it adds at most 2^11 to a
  difficulty in the billions, so nothing changes until then. The fork ID does
  not change: block 6,300,000 is already a fork (the reward step to 6 VBC).
  **Upgrade every ovbc node before block 6,300,000**: older versions keep the
  bomb and split from the network at that block.

## OpenVirBiCoin (ovbc) v3.3.10

Networking:
* **Count the block reward reductions as forks in the fork ID** (EIP-2124),
  matching go-virbicoin. gvbc lists every reduction block (4,200,000,
  6,300,000, …, 16,800,000) as a fork, while ovbc up to v3.3.9 only listed
  blocks 100,000,000 and 500,000,000. The two clients announce the same fork
  ID until block 4,200,000; from that block on, gvbc and ovbc v3.3.9 or older
  reject each other's handshake. **Upgrade every ovbc node before block
  4,200,000.**

## OpenVirBiCoin (ovbc) v3.3.9

Client:
* Name the client "Open VirBiCoin" in the `--version` and `--help` banners,
  which still showed the upstream "OpenEthereum Client." title, and show
  `ovbc` instead of `openethereum` in the `--help` usage lines.

Platforms and CI:
* Build the Linux release binaries in an Ubuntu 22.04 container on Ubuntu
  24.04 runners. GitHub retires the `ubuntu-22.04` runners on 2027-04-17; the
  container keeps the binaries running on Ubuntu 22.04, Debian 12 and newer
  (glibc 2.34+, GCC 12+ C++ runtime).
* Pin the CI runner images (`ubuntu-24.04`, `windows-2022`) instead of the
  `-latest` labels, which moved to Ubuntu 26.04 and to a Windows image without
  the Visual Studio 2022 that the build targets.
* Move the workflows to the Node 24 releases of the GitHub Actions they use;
  GitHub removed Node 20 from its runners in September 2026.

Release process:
* `build/release.sh` refuses to release a version whose CHANGELOG.md entry on
  main is missing or still marked unreleased, so the release notes reach both
  main and `release/X.Y`.

Documentation:
* Bring the v3.3.7 and v3.3.8 release notes to main and correct the v3.3.8
  reward schedule (the first reduction is at block 4,200,000).
* Update the README and the contributing, issue and code-of-conduct files for
  VirBiCoin; they still pointed to the archived OpenEthereum project.

## OpenVirBiCoin (ovbc) v3.3.8

Consensus:
* **Gradual block reward reduction**, matching go-virbicoin: the reward stays
  at 8 VBC until block 4,200,000, then decreases by 1 VBC every 2,100,000
  blocks (8 → 7 → … → 1 VBC) and stays at the 1 VBC minimum from block
  16,800,000, encoded as `blockReward` boundaries in the built-in VirBiCoin
  chain spec.

Platforms and CI:
* Publish **macOS** release binaries for both **darwin x86_64** (Intel) and
  **darwin aarch64 (Apple Silicon)**, alongside linux x86_64/aarch64 and
  windows x86_64. The binaries are portable Mach-O executables linking only
  system libraries.
* Patch the pinned `ring 0.14.6` locally (`patches/ring`) to support Apple
  Silicon by reusing its bundled Mach-O arm64 (iOS) assembly — the same
  mapping ring 0.16.16 later introduced upstream.
* Fix the bundled RocksDB 5.14 CMake build treating "Darwin + arm" as an iOS
  cross build: it forced `ROCKSDB_LITE`, which silently stripped the whole
  RocksDB C API on Apple Silicon and broke the final link.
* Windows arm64 remains unsupported (`winapi 0.2`/`mio 0.6` have no aarch64
  definitions and `ring` only gained Windows arm64 support in 0.17);
  Windows-on-ARM users can run the x86_64 binary through Windows 11's
  built-in x64 emulation.

Toolchain and build:
* Force-include `<cstdint>` for the vendored RocksDB so it builds with GCC 13.
* Add git hooks mirroring the CI checks (rustfmt on commit, `cargo check` and
  chainspec validation on push) and simplify the CI workflows.

## OpenVirBiCoin (ovbc) v3.3.7

First public stable release of **openvirbicoin** (`ovbc`), a rebrand of
OpenEthereum v3.3.5 with the VirBiCoin network built in. Download a prebuilt
binary from the Releases page and run it with no arguments to join VirBiCoin
(chainId 329). `ovbc` is the Rust counterpart to
[go-virbicoin](https://github.com/virbicoin/go-virbicoin) (`gvbc`).

VirBiCoin integration:
* Ship the VirBiCoin chain spec (`virbicoin.json`) built into the binary; its
  genesis matches go-virbicoin exactly (genesis hash
  `0xaf01408e82a705db6a1e6fd2e24c2435b4182c361ff75dc082a3cd06b703ba34`,
  chainId/networkId 329, Ethash, fixed 8 VBC block reward).
* Default to the VirBiCoin spec and ports out of the box (P2P 28329, HTTP-RPC
  8329, WS 8330); zero-argument startup connects to VirBiCoin.
* Rebrand the binary to `ovbc`, the data directory to `openvirbicoin`
  (`~/.local/share/openvirbicoin` on Linux), and the network client id.

Versioning and release cycle:
* Report the client version in go-virbicoin form, e.g.
  `Ovbc/v3.3.7-stable/linux-amd64/rustc1.75.0` (Go-style `os-arch`, no commit or
  date suffix). `-stable` for `--features final` builds, `-unstable` otherwise.
* Adopt the go-ethereum / go-virbicoin unstable/stable branch model with a
  semi-automated `build/release.sh` helper.

Bug fixes:
* **rpc**: report `web3_clientVersion` without the doubled leading slash.
  Upstream OpenEthereum doubled the first `/` to leave an empty identity slot,
  which made eth-netstats display `Ovbc//v...`; it now reports
  `Ovbc/v3.3.7-stable/...` to match gvbc.

Toolchain and build:
* Upgrade the toolchain from rustc 1.58.1 to **Rust 1.75.0** and fix a `net2`
  socket regression (yanked `net2 0.2.33` caused an "Invalid argument (os error
  22)" at startup); pin `net2 0.2.39` / `libc 0.2.139` / `fs-swap 0.2.6`.
* Build the vendored RocksDB/snappy on modern toolchains and **Visual Studio
  2022** (add `<chrono>`, bump `cmake_minimum_required` to 3.5, fix the
  `autovector` iterator for MSVC `std::sort`, and link the dynamic `/MD` CRT to
  match Rust). Upgrade the `cmake`/`cc` build deps for VS2022.

Platforms and CI:
* Publish prebuilt release binaries from GitHub Actions for **linux x86_64**,
  **linux aarch64 (arm64)** and **windows x86_64 (amd64)**, each with a SHA-256
  checksum. (macOS and Windows arm64 are not yet supported due to the pinned
  `ring 0.14`.)

## OpenEthereum v3.3.5

Enhancements:
* Support for POSDAO contract hardfork (#633)
* Update rpc server (#619)

## OpenEthereum v3.3.4

Enhancements:
* EIP-712: Update logos and rewrite type parser (now builds on Rust 1.58.1) (#463)
* Handling of incoming transactions with maxFeePerGas lower than current baseFee (#604)
* Update transaction replacement (#607)

## OpenEthereum v3.3.3

Enhancements:
* Implement eip-3607 (#593)

Bug fixes:
* Add type field for legacy transactions in RPC calls (#580)
* Makes eth_mining to return False if not is not allowed to seal (#581)
* Made nodes data concatenate as RLP sequences instead of bytes (#598)

## OpenEthereum v3.3.2

Enhancements:
* London hardfork block: Sokol (24114400)

Bug fixes:
* Fix for maxPriorityFeePerGas overflow

## OpenEthereum v3.3.1

Enhancements:
* Add eth_maxPriorityFeePerGas implementation (#570)
* Add a bootnode for Kovan

Bug fixes:
* Fix for modexp overflow in debug mode (#578)

## OpenEthereum v3.3.0

Enhancements:
* Add `validateServiceTransactionsTransition` spec option to be able to enable additional checking of zero gas price transactions by block verifier

## OpenEthereum v3.3.0-rc.15

* Revert eip1559BaseFeeMinValue activation on xDai at London hardfork block

## OpenEthereum v3.3.0-rc.14

Enhancements:
* Add eip1559BaseFeeMinValue and eip1559BaseFeeMinValueTransition spec options
* Activate eip1559BaseFeeMinValue on xDai at London hardfork block (19040000), set it to 20 GWei
* Activate eip1559BaseFeeMinValue on POA Core at block 24199500 (November 8, 2021), set it to 10 GWei
* Delay difficulty bomb to June 2022 for Ethereum Mainnet (EIP-4345)

## OpenEthereum v3.3.0-rc.13

Enhancements:
* London hardfork block: POA Core (24090200)

## OpenEthereum v3.3.0-rc.12

Enhancements:
* London hardfork block: xDai (19040000)

## OpenEthereum v3.3.0-rc.11

Bug fixes:
* Ignore GetNodeData requests only for non-AuRa chains

## OpenEthereum v3.3.0-rc.10

Enhancements:
* Add eip1559FeeCollector and eip1559FeeCollectorTransition spec options

## OpenEthereum v3.3.0-rc.9

Bug fixes:
* Add service transactions support for EIP-1559
* Fix MinGasPrice config option for POSDAO and EIP-1559

Enhancements:
* min_gas_price becomes min_effective_priority_fee
* added version 4 for TxPermission contract

## OpenEthereum v3.3.0-rc.8

Bug fixes:
* Ignore GetNodeData requests (#519)

## OpenEthereum v3.3.0-rc.7

Bug fixes:
* GetPooledTransactions is sent in invalid form (wrong packet id)

## OpenEthereum v3.3.0-rc.6

Enhancements:
* London hardfork block: kovan (26741100) (#502)

## OpenEthereum v3.3.0-rc.4

Enhancements:
* London hardfork block: mainnet (12,965,000) (#475)
* Support for eth/66 protocol version (#465)
* Bump ethereum/tests to v9.0.3
* Add eth_feeHistory

Bug fixes:
* GetNodeData from eth63 is missing (#466)
* Effective gas price not omitting (#477)
* London support in openethereum-evm (#479)
* gasPrice is required field for Transaction object (#481)

## OpenEthereum v3.3.0-rc.3

Bug fixes:
* Add effective_gas_price to eth_getTransactionReceipt #445 (#450)
* Update eth_gasPrice to support EIP-1559 #449 (#458)
* eth_estimateGas returns "Requires higher than upper limit of X" after London Ropsten Hard Fork #459 (#460)

## OpenEthereum v3.3.0-rc.2

Enhancements:
* EIP-1559: Fee market change for ETH 1.0 chain
* EIP-3198: BASEFEE opcode
* EIP-3529: Reduction in gas refunds
* EIP-3541: Reject new contracts starting with the 0xEF byte
* Delay difficulty bomb to December 2021 (EIP-3554)
* London hardfork blocks: goerli (5,062,605), rinkeby (8,897,988), ropsten (10,499,401)
* Add chainspecs for aleut and baikal
* Bump ethereum/tests to v9.0.2

## OpenEthereum v3.2.6

Enhancement:
* Berlin hardfork blocks: poacore (21,364,900), poasokol (21,050,600)

## OpenEthereum v3.2.5

Bug fixes:
* Backport: Block sync stopped without any errors. #277 (#286)
* Strict memory order (#306)

Enhancements:
* Executable queue for ancient blocks inclusion (#208)
* Backport AuRa commits for xdai (#330)
* Add Nethermind to clients that accept service transactions (#324)
* Implement the filter argument in parity_pendingTransactions (#295)
* Ethereum-types and various libs upgraded (#315)
* [evmbin] Omit storage output, now for std-json (#311)
* Freeze pruning while creating snapshot (#205)
* AuRa multi block reward (#290)
* Improved metrics. DB read/write. prometheus prefix config (#240)
* Send RLPx auth in EIP-8 format (#287)
* rpc module reverted for RPC JSON api (#284)
* Revert "Remove eth/63 protocol version (#252)"
* Support for eth/65 protocol version (#366)
* Berlin hardfork blocks: kovan (24,770,900), xdai (16,101,500)
* Bump ethereum/tests to v8.0.3

devops:
* Upgrade docker alpine to `v1.13.2`. for rust `v1.47`.
* Send SIGTERM instead of SIGHUP to OE daemon (#317)

## OpenEthereum v3.2.4

* Fix for Typed transaction broadcast.

## OpenEthereum v3.2.3

* Hotfix for berlin consensus error.

## OpenEthereum v3.2.2-rc.1

Bug fixes:
* Backport: Block sync stopped without any errors. #277 (#286)
* Strict memory order (#306)

Enhancements:
* Executable queue for ancient blocks inclusion (#208)
* Backport AuRa commits for xdai (#330)
* Add Nethermind to clients that accept service transactions (#324)
* Implement the filter argument in parity_pendingTransactions (#295) 
* Ethereum-types and various libs upgraded (#315)
* Bump ethereum/tests to v8.0.2
* [evmbin] Omit storage output, now for std-json (#311)
* Freeze pruning while creating snapshot (#205)
* AuRa multi block reward (#290)
* Improved metrics. DB read/write. prometheus prefix config (#240)
* Send RLPx auth in EIP-8 format (#287)
* rpc module reverted for RPC JSON api (#284)
* Revert "Remove eth/63 protocol version (#252)"

devops:
* Upgrade docker alpine to `v1.13.2`. for rust `v1.47`.
* Send SIGTERM instead of SIGHUP to OE daemon (#317)

## OpenEthereum v3.2.1

Hot fix issue, related to initial sync:
* Initial sync gets stuck. (#318)

## OpenEthereum v3.2.0

Bug fixes:
* Update EWF's chains with Istanbul transition block numbers (#11482) (#254)
* fix Supplied instant is later than self (#169)
* ethcore/snapshot: fix double-lock in Service::feed_chunk (#289)

Enhancements:
* Berlin hardfork blocks: mainnet (12,244,000), goerli (4,460,644), rinkeby (8,290,928) and ropsten (9,812,189)
* yolo3x spec (#241)
* EIP-2930 RPC support
* Remove eth/63 protocol version (#252)
* Snapshot manifest block added to prometheus (#232)
* EIP-1898: Allow default block parameter to be blockHash
* Change ProtocolId to U64
* Update ethereum/tests
