// Copyright 2015-2020 Parity Technologies (UK) Ltd.
// This file is part of OpenEthereum.

// OpenEthereum is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// OpenEthereum is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with OpenEthereum.  If not, see <http://www.gnu.org/licenses/>.

//! Ethereum protocol module.
//!
//! Contains all Ethereum network specific stuff, such as denominations and
//! consensus specifications.

/// Export the denominations module.
pub mod denominations;
/// Export the ethash module.
pub mod ethash;

pub use self::{denominations::*, ethash::Ethash};

use super::spec::*;
use machine::EthereumMachine;

/// Load chain spec from `SpecParams` and JSON.
pub fn load<'a, T: Into<Option<SpecParams<'a>>>>(params: T, b: &[u8]) -> Spec {
    match params.into() {
        Some(params) => Spec::load(params, b),
        None => Spec::load(&::std::env::temp_dir(), b),
    }
    .expect("chain spec is invalid")
}

fn load_machine(b: &[u8]) -> EthereumMachine {
    Spec::load_machine(b).expect("chain spec is invalid")
}

/// Create a new Foundation mainnet chain spec.
pub fn new_foundation<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/foundation.json"),
    )
}

/// Create a new VirBiCoin mainnet chain spec.
pub fn new_virbicoin<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/virbicoin.json"),
    )
}

/// Create a new VirBiCoin Testnet (chain ID 3290) chain spec.
pub fn new_virbicoin_testnet<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/virbicoin-testnet.json"),
    )
}

/// Create a new POA Network mainnet chain spec.
pub fn new_poanet<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/poacore.json"),
    )
}

/// Create a new xDai chain spec.
pub fn new_xdai<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/xdai.json"),
    )
}

/// Create a new Volta mainnet chain spec.
pub fn new_volta<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/volta.json"),
    )
}

/// Create a new EWC mainnet chain spec.
pub fn new_ewc<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/ewc.json"),
    )
}

/// Create a new Musicoin mainnet chain spec.
pub fn new_musicoin<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    // The musicoin chain spec uses a block reward contract which can be found at
    // https://gist.github.com/andresilva/6f2afaf9486732a0797f4bdeae018ee9
    load(
        params.into(),
        include_bytes!("../../res/chainspec/musicoin.json"),
    )
}

/// Create a new Ellaism mainnet chain spec.
pub fn new_ellaism<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/ellaism.json"),
    )
}

/// Create a new MIX mainnet chain spec.
pub fn new_mix<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/mix.json"),
    )
}

/// Create a new Callisto chain spec
pub fn new_callisto<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/callisto.json"),
    )
}

/// Create a new Morden testnet chain spec.
pub fn new_morden<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/morden.json"),
    )
}

/// Create a new Ropsten testnet chain spec.
pub fn new_ropsten<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/ropsten.json"),
    )
}

/// Create a new Kovan testnet chain spec.
pub fn new_kovan<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/kovan.json"),
    )
}

/// Create a new Rinkeby testnet chain spec.
pub fn new_rinkeby<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/rinkeby.json"),
    )
}

/// Create a new Görli testnet chain spec.
pub fn new_goerli<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/goerli.json"),
    )
}

/// Create a new POA Sokol testnet chain spec.
pub fn new_sokol<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/poasokol.json"),
    )
}
/// Create a new YOLO spec
pub fn new_yolo3<'a, T: Into<SpecParams<'a>>>(params: T) -> Spec {
    load(
        params.into(),
        include_bytes!("../../res/chainspec/yolo3.json"),
    )
}

// For tests

/// Create a new Foundation Frontier-era chain spec as though it never changes to Homestead.
pub fn new_frontier_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/frontier_test.json"),
    )
}

/// Create a new Ropsten chain spec.
pub fn new_ropsten_test() -> Spec {
    load(None, include_bytes!("../../res/chainspec/ropsten.json"))
}

/// Create a new Foundation Homestead-era chain spec as though it never changed from Frontier.
pub fn new_homestead_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/homestead_test.json"),
    )
}

/// Create a new Foundation Homestead-EIP150-era chain spec as though it never changed from Homestead/Frontier.
pub fn new_eip150_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/eip150_test.json"),
    )
}

/// Create a new Foundation Homestead-EIP161-era chain spec as though it never changed from Homestead/Frontier.
pub fn new_eip161_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/eip161_test.json"),
    )
}

/// Create a new Foundation Frontier/Homestead/DAO chain spec with transition points at #5 and #8.
pub fn new_transition_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/transition_test.json"),
    )
}

/// Create a new Foundation Mainnet chain spec without genesis accounts.
pub fn new_mainnet_like() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/frontier_like_test.json"),
    )
}

/// Create a new Foundation Byzantium era spec.
pub fn new_byzantium_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/byzantium_test.json"),
    )
}

/// Create a new Foundation Constantinople era spec.
pub fn new_constantinople_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/constantinople_test.json"),
    )
}

/// Create a new Foundation St. Peter's (Contantinople Fix) era spec.
pub fn new_constantinople_fix_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/st_peters_test.json"),
    )
}

/// Create a new Foundation Istanbul era spec.
pub fn new_istanbul_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/istanbul_test.json"),
    )
}

/// Create a new BizantiumToConstaninopleFixAt5 era spec.
pub fn new_byzantium_to_constantinoplefixat5_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/byzantium_to_constantinoplefixat5_test.json"),
    )
}

/// Create a new Foundation Berlin era spec.
pub fn new_berlin_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/berlin_test.json"),
    )
}

/// Create a new Foundation London era spec.
pub fn new_london_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/london_test.json"),
    )
}

/// Create a new BerlinToLondonAt5 era spec.
pub fn new_berlin_to_london_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/berlin_to_londonat5_test.json"),
    )
}

/// Create a new Musicoin-MCIP3-era spec.
pub fn new_mcip3_test() -> Spec {
    load(
        None,
        include_bytes!("../../res/chainspec/test/mcip3_test.json"),
    )
}

// For tests

/// Create a new Foundation Frontier-era chain spec as though it never changes to Homestead.
pub fn new_frontier_test_machine() -> EthereumMachine {
    load_machine(include_bytes!(
        "../../res/chainspec/test/frontier_test.json"
    ))
}

/// Create a new Foundation Homestead-era chain spec as though it never changed from Frontier.
pub fn new_homestead_test_machine() -> EthereumMachine {
    load_machine(include_bytes!(
        "../../res/chainspec/test/homestead_test.json"
    ))
}

/// Create a new Foundation London era chain spec.
pub fn new_london_test_machine() -> EthereumMachine {
    load_machine(include_bytes!("../../res/chainspec/test/london_test.json"))
}

/// Create a new Foundation Homestead-EIP210-era chain spec as though it never changed from Homestead/Frontier.
pub fn new_eip210_test_machine() -> EthereumMachine {
    load_machine(include_bytes!("../../res/chainspec/test/eip210_test.json"))
}

/// Create a new Foundation Byzantium era spec.
pub fn new_byzantium_test_machine() -> EthereumMachine {
    load_machine(include_bytes!(
        "../../res/chainspec/test/byzantium_test.json"
    ))
}

/// Create a new Foundation Constantinople era spec.
pub fn new_constantinople_test_machine() -> EthereumMachine {
    load_machine(include_bytes!(
        "../../res/chainspec/test/constantinople_test.json"
    ))
}

/// Create a new Foundation St. Peter's (Contantinople Fix) era spec.
pub fn new_constantinople_fix_test_machine() -> EthereumMachine {
    load_machine(include_bytes!(
        "../../res/chainspec/test/st_peters_test.json"
    ))
}

/// Create a new Foundation Istanbul era spec.
pub fn new_istanbul_test_machine() -> EthereumMachine {
    load_machine(include_bytes!(
        "../../res/chainspec/test/istanbul_test.json"
    ))
}

/// Create a new Musicoin-MCIP3-era spec.
pub fn new_mcip3_test_machine() -> EthereumMachine {
    load_machine(include_bytes!("../../res/chainspec/test/mcip3_test.json"))
}

/// Create new Kovan spec with wasm activated at certain block
pub fn new_kovan_wasm_test_machine() -> EthereumMachine {
    load_machine(include_bytes!(
        "../../res/chainspec/test/kovan_wasm_test.json"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ethereum_types::{H160, H256, U256};
    use state::*;
    use std::str::FromStr;
    use test_helpers::get_temp_state_db;
    use types::{view, views::BlockView};

    /// Petersburg and Istanbul activate at Miche (6,300,000), so they add no fork block of their own.
    #[test]
    fn virbicoin_fork_blocks_match_gvbc() {
        let spec = new_virbicoin(&::std::env::temp_dir());
        let forks: Vec<_> = spec.hard_forks.into_iter().filter(|&n| n != 0).collect();
        assert_eq!(
            forks,
            vec![4_200_000, 6_300_000, 8_400_000, 10_500_000, 12_600_000, 14_700_000, 16_800_000]
        );
    }

    /// The built-in VirBiCoin Testnet must start from the same genesis block as `gvbc --testnet`
    /// (core.DefaultTestnetGenesisBlock in go-virbicoin), or the two clients cannot peer.
    #[test]
    fn virbicoin_testnet_genesis_hash_matches_gvbc() {
        let spec = new_virbicoin_testnet(&::std::env::temp_dir());
        assert_eq!(spec.chain_id(), 3290);
        assert_eq!(spec.network_id(), 3290);
        assert_eq!(spec.data_dir, "virbicoin-testnet");
        assert_eq!(
            spec.genesis_header().hash(),
            H256::from_str("653f32f8764deca7f0a4263f7cba4b6d5cb321a846e3af38b02b58610082c83c")
                .unwrap()
        );
    }

    /// The testnet counts no reward steps in its fork ID (only chain 329 does), so its only fork
    /// block is Petersburg + Istanbul at 1,000, the same list go-virbicoin gathers from its
    /// testnet ChainConfig.
    #[test]
    fn virbicoin_testnet_fork_blocks_match_gvbc() {
        let spec = new_virbicoin_testnet(&::std::env::temp_dir());
        let forks: Vec<_> = spec.hard_forks.into_iter().filter(|&n| n != 0).collect();
        assert_eq!(forks, vec![1_000]);
    }

    /// The Miche fork (block 6,300,000) removes the difficulty bomb: up to its last block the
    /// difficulty is the Constantinople one, bomb delayed by 5,000,000 blocks; from its first
    /// block on there is no exponential factor. go-virbicoin checks the same cases
    /// (consensus/ethash TestMicheRemovesTheBomb): the two clients must agree.
    #[test]
    fn virbicoin_miche_removes_difficulty_bomb() {
        use types::header::Header;

        let spec = new_virbicoin(&::std::env::temp_dir());
        // (block, seconds after its parent, the parent has uncles, difficulty)
        let cases: [(u64, u64, bool, u64); 8] = [
            // before Miche the bomb adds 2^((block - 5,000,000) / 100,000 - 2) from 5,200,000
            (5_199_999, 13, false, 24_000_000_000),
            (5_200_000, 13, false, 24_000_000_001),
            (6_299_999, 13, false, 24_000_001_024),
            (6_299_999, 5, true, 24_093_751_024), // + 24e9 / 512 * 2 after uncles
            // from Miche on there is no bomb
            (6_300_000, 13, false, 24_000_000_000),
            (6_300_000, 5, true, 24_093_750_000),
            (7_500_000, 13, false, 24_000_000_000), // the bomb would add 2^23
            (8_400_000, 40, false, 23_859_375_000), // - 24e9 / 512 * 3 for a slow block
        ];
        for &(number, gap, uncles, want) in cases.iter() {
            let mut parent = Header::default();
            parent.set_number(number - 1);
            parent.set_timestamp(1_000_000);
            parent.set_difficulty(U256::from(24_000_000_000u64));
            if uncles {
                parent.set_uncles_hash(H256::from_low_u64_be(1));
            }
            let mut header = Header::default();
            header.set_number(number);
            header.set_timestamp(1_000_000 + gap);
            spec.engine.populate_from_parent(&mut header, &parent);
            assert_eq!(
                *header.difficulty(),
                U256::from(want),
                "block {} ({} s after its parent, uncles {})",
                number,
                gap,
                uncles
            );
        }
    }

    /// The reward vectors around the Quiche fork (block 4,200,000: 8 -> 7 VBC). go-virbicoin,
    /// vbc-pool and vbc-explorer test the same file; its amounts come from the written rule, not
    /// from a client, and the pinned hash keeps this copy the same as theirs. Every case is a
    /// block opened at its mainnet height on top of the genesis state and closed with its uncles:
    /// the balances afterwards are the rewards. The mainnet and the testnet spec each carry their
    /// own reward table, so both go through.
    #[test]
    fn virbicoin_quiche_reward_vectors() {
        use block::OpenBlock;
        use crypto::digest;
        use rustc_hex::ToHex;
        use std::sync::Arc;
        use types::header::Header;

        let raw = include_str!("../../res/virbicoin/quiche_reward_vectors.json");
        let sum: String = digest::sha256(raw.as_bytes()).to_hex();
        assert_eq!(
            sum, "05025d487101ad54472b6938bf8ee37e89593e6bbb242d692e30344370c8ba39",
            "res/virbicoin/quiche_reward_vectors.json is not the shared file"
        );
        let vectors: serde_json::Value = serde_json::from_str(raw).unwrap();
        let wei = |v: &serde_json::Value| U256::from_dec_str(v.as_str().unwrap()).unwrap();
        let fork_block = vectors["forkBlock"].as_u64().unwrap();
        let cases = vectors["cases"].as_array().unwrap();
        assert!(!cases.is_empty());

        let mainnet = new_virbicoin(&::std::env::temp_dir());
        assert_eq!(mainnet.chain_id(), vectors["chainId"].as_u64().unwrap());
        // the fork ID counts the same block
        assert!(mainnet.hard_forks.contains(&fork_block));

        let miner = H160::from_low_u64_be(0xa0);
        for spec in vec![mainnet, new_virbicoin_testnet(&::std::env::temp_dir())] {
            let chain = spec.chain_id();
            for case in cases {
                let name = case["name"].as_str().unwrap();
                let number = case["block"].as_u64().unwrap();
                let uncles = case["uncles"].as_array().unwrap();
                let uncle_wei = case["uncleWei"].as_array().unwrap();
                assert_eq!(uncles.len(), uncle_wei.len(), "{}", name);

                let mut parent = spec.genesis_header();
                parent.set_number(number - 1);
                let db = spec
                    .ensure_db_good(get_temp_state_db(), &Default::default())
                    .unwrap();
                let mut block = OpenBlock::new(
                    &*spec.engine,
                    Default::default(),
                    false,
                    db,
                    &parent,
                    Arc::new(vec![parent.hash()]),
                    miner,
                    (3141562.into(), 31415620.into()),
                    vec![],
                    false,
                    None,
                )
                .unwrap();
                let mut uncle_miners = Vec::new();
                for (i, height) in uncles.iter().enumerate() {
                    let mut uncle = Header::new();
                    uncle.set_number(height.as_u64().unwrap());
                    uncle.set_author(H160::from_low_u64_be(0xb0 + i as u64));
                    uncle_miners.push(*uncle.author());
                    block.push_uncle(uncle).unwrap();
                }
                let block = block.close().unwrap();

                let mut issued = block.state.balance(&miner).unwrap();
                assert_eq!(
                    issued,
                    wei(&case["minerWei"]),
                    "chain {}, {}: the miner of block {}",
                    chain,
                    name,
                    number
                );
                for (i, uncle_miner) in uncle_miners.iter().enumerate() {
                    let got = block.state.balance(uncle_miner).unwrap();
                    assert_eq!(
                        got,
                        wei(&uncle_wei[i]),
                        "chain {}, {}: the miner of uncle {} in block {}",
                        chain,
                        name,
                        uncles[i],
                        number
                    );
                    issued = issued + got;
                }
                assert_eq!(
                    issued,
                    wei(&case["issuedWei"]),
                    "chain {}, {}: block {} issues",
                    chain,
                    name,
                    number
                );
            }
        }
    }

    #[test]
    fn ensure_db_good() {
        let spec = new_morden(&::std::env::temp_dir());
        let engine = &spec.engine;
        let genesis_header = spec.genesis_header();
        let db = spec
            .ensure_db_good(get_temp_state_db(), &Default::default())
            .unwrap();
        let s = State::from_existing(
            db,
            genesis_header.state_root().clone(),
            engine.account_start_nonce(0),
            Default::default(),
        )
        .unwrap();
        assert_eq!(
            s.balance(&H160::from_str("0000000000000000000000000000000000000001").unwrap())
                .unwrap(),
            1u64.into()
        );
        assert_eq!(
            s.balance(&H160::from_str("0000000000000000000000000000000000000002").unwrap())
                .unwrap(),
            1u64.into()
        );
        assert_eq!(
            s.balance(&H160::from_str("0000000000000000000000000000000000000003").unwrap())
                .unwrap(),
            1u64.into()
        );
        assert_eq!(
            s.balance(&H160::from_str("0000000000000000000000000000000000000004").unwrap())
                .unwrap(),
            1u64.into()
        );
        assert_eq!(
            s.balance(&H160::from_str("102e61f5d8f9bc71d0ad4a084df4e65e05ce0e1c").unwrap())
                .unwrap(),
            U256::from(1u64) << 200
        );
        assert_eq!(
            s.balance(&H160::from_str("0000000000000000000000000000000000000000").unwrap())
                .unwrap(),
            0u64.into()
        );
    }

    #[test]
    fn morden() {
        let morden = new_morden(&::std::env::temp_dir());

        assert_eq!(
            morden.state_root(),
            H256::from_str("f3f4696bbf3b3b07775128eb7a3763279a394e382130f27c21e70233e04946a9")
                .unwrap()
        );
        let genesis = morden.genesis_block();
        assert_eq!(
            view!(BlockView, &genesis).header_view().hash(),
            H256::from_str("0cd786a2425d16f152c658316c423e6ce1181e15c3295826d7c9904cba9ce303")
                .unwrap()
        );

        let _ = morden.engine;
    }

    #[test]
    fn frontier() {
        let frontier = new_foundation(&::std::env::temp_dir());

        assert_eq!(
            frontier.state_root(),
            H256::from_str("d7f8974fb5ac78d9ac099b9ad5018bedc2ce0a72dad1827a1709da30580f0544")
                .unwrap()
        );
        let genesis = frontier.genesis_block();
        assert_eq!(
            view!(BlockView, &genesis).header_view().hash(),
            H256::from_str("d4e56740f876aef8c010b86a40d5f56745a118d0906a34e69aec8c0db1cb8fa3")
                .unwrap()
        );

        let _ = frontier.engine;
    }
}
