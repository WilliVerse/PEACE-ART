//! # TemplateQuest Contract
//!
//! Soroban port of `quests/template_quest.cairo`.
//!
//! ## Quest logic
//! The quest is claimable once the target template (identified by `template_id`)
//! has been marked as complete on the canvas contract. Any user who contributed
//! at least one pixel inside the template region may claim the reward.
//! "Contribution" is verified by checking `get_user_pixels_placed_day_color`
//! for the pixels within the template bounds.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestKey {
    CanvasContract,
    Reward,
    TemplateId,
    Claimed(Address),
}

#[contract]
pub struct TemplateQuest;

#[contractimpl]
impl TemplateQuest {
    /// Initialise the quest.
    ///
    /// # TODO — Implementation
    /// Store `canvas_contract`, `reward`, and `template_id` in instance storage.
    pub fn initialize(
        env: Env,
        canvas_contract: Address,
        reward: u32,
        template_id: u32,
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

    /// Return whether the template is complete and the user contributed to it.
    ///
    /// # TODO — Implementation
    /// 1. Assert user has not already claimed.
    /// 2. Cross-contract call `is_template_complete(template_id)` on canvas contract.
    ///    Return false if template is not yet complete.
    /// 3. Cross-contract call `get_template(template_id)` to get position/width/height.
    /// 4. Iterate over all pixels in the template region and check if any were
    ///    last placed by `user` (via `get_pixel_owner`). Return true if found.
    pub fn is_claimable(
        env: Env,
        user: Address,
        day_index: u32,
        calldata: Vec<soroban_sdk::Val>,
    ) -> bool {
        // TODO: implement — see doc above
        todo!("is_claimable")
    }

    /// Claim the template quest reward.
    ///
    /// # TODO — Implementation
    /// 1. Require `user.require_auth()`.
    /// 2. Call `is_claimable` — return 0 if not eligible.
    /// 3. Mark `QuestKey::Claimed(user) = true` (not day-specific, one-time claim).
    /// 4. Return reward amount.
    pub fn claim(env: Env, user: Address, calldata: Vec<soroban_sdk::Val>) -> u32 {
        // TODO: implement — see doc above
        todo!("claim")
    }
}
