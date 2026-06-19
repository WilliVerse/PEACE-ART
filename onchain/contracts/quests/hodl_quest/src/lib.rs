//! # HodlQuest Contract
//!
//! Soroban port of `quests/hodl_quest.cairo`.
//!
//! ## Quest logic
//! The user must hold at least `token_amount` of a specified SAC token at the
//! time of claiming. The balance is verified via a live cross-contract call to
//! the token contract — there is no snapshot, so users must actually hold the
//! tokens when they call `claim`.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestKey {
    CanvasContract,
    TokenContract,
    Reward,
    TokenAmount,
    IsDaily,
    Claimed(Address, u32),
}

#[contract]
pub struct HodlQuest;

#[contractimpl]
impl HodlQuest {
    /// Initialise the quest.
    ///
    /// # TODO — Implementation
    /// Store `canvas_contract`, `token_contract` (SAC address), `reward`,
    /// `token_amount`, and `is_daily` in instance storage.
    pub fn initialize(
        env: Env,
        canvas_contract: Address,
        token_contract: Address,
        reward: u32,
        token_amount: i128,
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

    /// Return whether the user currently holds the required token balance.
    ///
    /// # TODO — Implementation
    /// 1. Assert not already claimed (if daily, check day; if main, check ever).
    /// 2. Cross-contract call via Soroban SAC token client:
    ///    ```rust
    ///    let balance = token::Client::new(&env, &token_contract).balance(&user);
    ///    ```
    /// 3. Return `balance >= token_amount`.
    pub fn is_claimable(
        env: Env,
        user: Address,
        day_index: u32,
        calldata: Vec<soroban_sdk::Val>,
    ) -> bool {
        // TODO: implement — see doc above
        todo!("is_claimable")
    }

    /// Claim the hodl quest reward.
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
