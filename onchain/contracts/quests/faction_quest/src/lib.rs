//! # FactionQuest Contract
//!
//! Soroban port of `quests/faction_quest.cairo`.
//!
//! ## Quest logic
//! The user must be a member of a specific faction (verified via
//! `get_user_faction(user)` on the canvas contract) and must have placed at
//! least `pixels_needed` pixels today while using their faction allocation.
//! Faction pixel placements are tracked by the `FactionPixelsPlaced` event;
//! the off-chain backend should maintain an index, or the contract can query
//! user stats cross-contract.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestKey {
    CanvasContract,
    Reward,
    FactionId,
    PixelsNeeded,
    Claimed(Address, u32),
}

#[contract]
pub struct FactionQuest;

#[contractimpl]
impl FactionQuest {
    /// Initialise the quest.
    ///
    /// # TODO — Implementation
    /// Store `canvas_contract`, `reward`, `faction_id` (0 = any faction), and
    /// `pixels_needed` in instance storage.
    pub fn initialize(
        env: Env,
        canvas_contract: Address,
        reward: u32,
        faction_id: u32,
        pixels_needed: u32,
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

    /// Return whether the user is in the required faction and has placed enough pixels.
    ///
    /// # TODO — Implementation
    /// 1. Assert not already claimed for this day.
    /// 2. Cross-contract call `get_user_faction(user)` on canvas contract.
    ///    If `faction_id != 0`, assert user is in that specific faction.
    ///    If `faction_id == 0`, assert user is in any faction (faction > 0).
    /// 3. Cross-contract call `get_user_pixels_placed_day(user, day_index)`.
    ///    Return `pixels >= pixels_needed`.
    pub fn is_claimable(
        env: Env,
        user: Address,
        day_index: u32,
        calldata: Vec<soroban_sdk::Val>,
    ) -> bool {
        // TODO: implement — see doc above
        todo!("is_claimable")
    }

    /// Claim the faction quest reward.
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
