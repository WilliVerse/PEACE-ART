//! # UsernameQuest Contract
//!
//! Soroban port of `quests/username_quest.cairo`.
//!
//! ## Quest logic
//! The user must have registered a username in the `UsernameStore` contract.
//! Verified by calling `get_username(user)` on the username store — the quest
//! is claimable if the returned value is `Some(username)`.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestKey {
    UsernameStore,
    Reward,
    Claimed(Address),
}

#[contract]
pub struct UsernameQuest;

#[contractimpl]
impl UsernameQuest {
    /// Initialise the quest.
    ///
    /// # TODO — Implementation
    /// Store `username_store` contract address and `reward` in instance storage.
    pub fn initialize(env: Env, username_store: Address, reward: u32) -> Result<(), ()> {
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

    /// Return whether the user has registered a username.
    ///
    /// # TODO — Implementation
    /// 1. Assert not already claimed.
    /// 2. Cross-contract call `get_username(user)` on the username store contract.
    /// 3. Return `true` if the result is `Some(_)`.
    pub fn is_claimable(
        env: Env,
        user: Address,
        day_index: u32,
        calldata: Vec<soroban_sdk::Val>,
    ) -> bool {
        // TODO: implement — see doc above
        todo!("is_claimable")
    }

    /// Claim the username quest reward.
    ///
    /// # TODO — Implementation
    /// 1. Require `user.require_auth()`.
    /// 2. Call `is_claimable` — return 0 if not eligible.
    /// 3. Mark `QuestKey::Claimed(user) = true` (one-time, not day-gated).
    /// 4. Return reward.
    pub fn claim(env: Env, user: Address, calldata: Vec<soroban_sdk::Val>) -> u32 {
        // TODO: implement — see doc above
        todo!("claim")
    }
}
