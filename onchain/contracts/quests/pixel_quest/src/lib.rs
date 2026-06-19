//! # PixelQuest Contract
//!
//! Soroban port of `quests/pixel_quest.cairo`.
//!
//! ## Quest logic
//! The user must have placed at least `pixels_needed` pixels on the main canvas
//! (either on a specific day, or in total, depending on the `is_daily` flag).
//! On successful claim, the quest contract awards `reward` extra pixels to the
//! caller via a callback to the main canvas contract.
//!
//! ## Quest interface
//! Every quest contract must expose:
//! - `get_reward(env) -> u32` — how many pixels are awarded
//! - `is_claimable(env, user, day_index, calldata) -> bool` — whether the user
//!   is eligible right now
//! - `claim(env, user, calldata) -> u32` — validate eligibility, mark claimed,
//!   and return the reward amount (canvas contract credits it)

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestKey {
    CanvasContract,
    Reward,
    PixelsNeeded,
    IsDaily,
    /// Claimed flag: (user, day_index) for daily, (user) for main quests
    Claimed(Address, u32),
}

#[contract]
pub struct PixelQuest;

#[contractimpl]
impl PixelQuest {
    /// Initialise the quest with its parameters.
    ///
    /// # TODO — Implementation
    /// Store `canvas_contract`, `reward`, `pixels_needed`, and `is_daily` flag
    /// in instance storage. Only callable once (check for existing init).
    pub fn initialize(
        env: Env,
        canvas_contract: Address,
        reward: u32,
        pixels_needed: u32,
        is_daily: bool,
    ) -> Result<(), ()> {
        // TODO: implement
        todo!("initialize")
    }

    /// Return the pixel reward granted on successful claim.
    ///
    /// # TODO — Implementation
    /// Read `QuestKey::Reward` from instance storage.
    pub fn get_reward(env: Env) -> u32 {
        // TODO: env.storage().instance().get(&QuestKey::Reward).unwrap()
        todo!("get_reward")
    }

    /// Return whether the quest is claimable by `user` on `day_index`.
    ///
    /// # TODO — Implementation
    /// 1. Assert the user has not already claimed this quest for the given day.
    /// 2. Cross-contract call: invoke `get_user_pixels_placed_day(user, day_index)`
    ///    (or `get_user_pixels_placed(user)` for non-daily) on the canvas contract.
    /// 3. Return `pixels_placed >= pixels_needed`.
    pub fn is_claimable(
        env: Env,
        user: Address,
        day_index: u32,
        calldata: Vec<soroban_sdk::Val>,
    ) -> bool {
        // TODO: implement — see doc above
        todo!("is_claimable")
    }

    /// Validate eligibility and return the reward amount.
    ///
    /// # TODO — Implementation
    /// 1. Require `user.require_auth()`.
    /// 2. Call `is_claimable` — return 0 if not eligible.
    /// 3. Mark `QuestKey::Claimed(user, day_index) = true`.
    /// 4. Return the reward amount (the canvas contract will credit it).
    pub fn claim(env: Env, user: Address, calldata: Vec<soroban_sdk::Val>) -> u32 {
        // TODO: implement — see doc above
        todo!("claim")
    }
}
