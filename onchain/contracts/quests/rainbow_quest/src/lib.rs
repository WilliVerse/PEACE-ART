//! # RainbowQuest Contract
//!
//! Soroban port of `quests/rainbow_quest.cairo`.
//!
//! ## Quest logic
//! The user must have placed at least one pixel in each of `num_colors` distinct
//! colors on a given day. The quest checks `get_user_pixels_placed_day_color`
//! for every color index from 0 to `color_count - 1` and counts how many have
//! at least one pixel placed. If `distinct_count >= num_colors`, the quest is
//! claimable.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestKey {
    CanvasContract,
    Reward,
    NumColors,
    Claimed(Address, u32),
}

#[contract]
pub struct RainbowQuest;

#[contractimpl]
impl RainbowQuest {
    /// Initialise the quest.
    ///
    /// # TODO — Implementation
    /// Store `canvas_contract`, `reward`, and `num_colors` in instance storage.
    pub fn initialize(
        env: Env,
        canvas_contract: Address,
        reward: u32,
        num_colors: u32,
    ) -> Result<(), ()> {
        // TODO: implement
        todo!("initialize")
    }

    /// Return the reward granted for completing this quest.
    ///
    /// # TODO — Implementation
    /// Read `QuestKey::Reward`.
    pub fn get_reward(env: Env) -> u32 {
        // TODO: implement
        todo!("get_reward")
    }

    /// Return whether the user has used at least `num_colors` distinct colors today.
    ///
    /// # TODO — Implementation
    /// 1. Assert not already claimed for today.
    /// 2. Cross-contract call `get_color_count()` on the canvas contract to get
    ///    the total color palette size.
    /// 3. Iterate 0..color_count; for each color call
    ///    `get_user_pixels_placed_day_color(user, day_index, color)`.
    ///    Count colors where result > 0.
    /// 4. Return `distinct_count >= num_colors`.
    pub fn is_claimable(
        env: Env,
        user: Address,
        day_index: u32,
        calldata: Vec<soroban_sdk::Val>,
    ) -> bool {
        // TODO: implement — see doc above
        todo!("is_claimable")
    }

    /// Claim the rainbow quest reward.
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
