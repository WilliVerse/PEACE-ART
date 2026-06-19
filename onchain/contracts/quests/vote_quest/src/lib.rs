//! # VoteQuest Contract
//!
//! Soroban port of `quests/vote_quest.cairo`.
//!
//! ## Quest logic
//! The user must have cast a color vote on the current day. Verified by calling
//! `get_user_vote(user, day_index)` on the canvas contract and checking the
//! result is non-zero.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestKey {
    CanvasContract,
    Reward,
    Claimed(Address, u32),
}

#[contract]
pub struct VoteQuest;

#[contractimpl]
impl VoteQuest {
    /// Initialise the quest.
    ///
    /// # TODO — Implementation
    /// Store `canvas_contract` and `reward` in instance storage.
    pub fn initialize(env: Env, canvas_contract: Address, reward: u32) -> Result<(), ()> {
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

    /// Return whether the user has voted in today's color election.
    ///
    /// # TODO — Implementation
    /// 1. Assert not already claimed for this day.
    /// 2. Cross-contract call `get_user_vote(user, day_index)` on canvas contract.
    /// 3. Return `vote != 0` (0 = no vote cast).
    pub fn is_claimable(
        env: Env,
        user: Address,
        day_index: u32,
        calldata: Vec<soroban_sdk::Val>,
    ) -> bool {
        // TODO: implement — see doc above
        todo!("is_claimable")
    }

    /// Claim the vote quest reward.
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
