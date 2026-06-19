//! # NftQuest Contract
//!
//! Soroban port of `quests/nft_quest.cairo`.
//!
//! ## Quest logic
//! The user must have minted at least `nfts_needed` NFTs from the canvas NFT
//! contract. This is verified by querying `total_supply` and checking the minter
//! field of recent tokens — or, more efficiently, by maintaining a per-user
//! mint count in the NFT contract and exposing a `get_mint_count(user)` view.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestKey {
    CanvasContract,
    NftContract,
    Reward,
    NftsNeeded,
    IsDaily,
    Claimed(Address, u32),
}

#[contract]
pub struct NftQuest;

#[contractimpl]
impl NftQuest {
    /// Initialise the quest.
    ///
    /// # TODO — Implementation
    /// Store `canvas_contract`, `nft_contract`, `reward`, `nfts_needed`, and
    /// `is_daily` in instance storage.
    pub fn initialize(
        env: Env,
        canvas_contract: Address,
        nft_contract: Address,
        reward: u32,
        nfts_needed: u32,
        is_daily: bool,
    ) -> Result<(), ()> {
        // TODO: implement
        todo!("initialize")
    }

    /// Return the reward pixels for this quest.
    ///
    /// # TODO — Implementation
    /// Read `QuestKey::Reward`.
    pub fn get_reward(env: Env) -> u32 {
        // TODO: implement
        todo!("get_reward")
    }

    /// Return whether the user has minted enough NFTs.
    ///
    /// # TODO — Implementation
    /// 1. Assert not already claimed for this day (if daily).
    /// 2. Cross-contract call: invoke `get_mint_count(user)` on the NFT contract
    ///    (or `get_mint_count_day(user, day_index)` for daily variant).
    ///    Add `get_mint_count` to the CanvasNFT contract as a view function that
    ///    tracks mints per user.
    /// 3. Return `mint_count >= nfts_needed`.
    pub fn is_claimable(
        env: Env,
        user: Address,
        day_index: u32,
        calldata: Vec<soroban_sdk::Val>,
    ) -> bool {
        // TODO: implement — see doc above
        todo!("is_claimable")
    }

    /// Claim the NFT quest reward.
    ///
    /// # TODO — Implementation
    /// 1. Require `user.require_auth()`.
    /// 2. Call `is_claimable` — return 0 if not eligible.
    /// 3. Mark claimed and return reward.
    pub fn claim(env: Env, user: Address, calldata: Vec<soroban_sdk::Val>) -> u32 {
        // TODO: implement — see doc above
        todo!("claim")
    }
}
