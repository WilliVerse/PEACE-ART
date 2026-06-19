//! # AuthorityQuest Contract
//!
//! Soroban port of `quests/authority_quest.cairo`.
//!
//! ## Quest logic
//! The host (authority) pre-approves specific addresses that may claim this
//! quest. The calldata passed to `claim` contains a signature or an approval
//! entry set by the host. This is useful for rewarding off-chain actions such
//! as social tasks, event attendance, or partnerships.
//!
//! ## Implementation options
//! Option A: The host pre-writes approvals on-chain via `approve_user`.
//! Option B: The calldata contains a host-signed message; the contract verifies
//!   it using `env.crypto().ed25519_verify()` with the host's public key.
//!
//! Option A is simpler; Option B avoids on-chain pre-writes but requires the
//! host to manage key material.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QuestKey {
    Host,
    Reward,
    Approved(Address),
    Claimed(Address),
}

#[contract]
pub struct AuthorityQuest;

#[contractimpl]
impl AuthorityQuest {
    /// Initialise the quest.
    ///
    /// # TODO — Implementation
    /// Store `host` address and `reward` in instance storage.
    pub fn initialize(env: Env, host: Address, reward: u32) -> Result<(), ()> {
        // TODO: implement
        todo!("initialize")
    }

    /// Pre-approve a list of addresses that may claim this quest (host only).
    ///
    /// # TODO — Implementation
    /// 1. Require `host.require_auth()`.
    /// 2. For each address in `users`, write `QuestKey::Approved(user) = true`.
    pub fn approve_users(env: Env, host: Address, users: Vec<Address>) -> Result<(), ()> {
        // TODO: implement — see doc above
        todo!("approve_users")
    }

    /// Return the reward pixels for this quest.
    ///
    /// # TODO — Implementation
    /// Read `QuestKey::Reward`.
    pub fn get_reward(env: Env) -> u32 {
        // TODO: implement
        todo!("get_reward")
    }

    /// Return whether the user has been approved by the host.
    ///
    /// # TODO — Implementation
    /// 1. Assert not already claimed.
    /// 2. Read `QuestKey::Approved(user)` — return its value (default false).
    pub fn is_claimable(
        env: Env,
        user: Address,
        day_index: u32,
        calldata: Vec<soroban_sdk::Val>,
    ) -> bool {
        // TODO: implement — see doc above
        todo!("is_claimable")
    }

    /// Claim the authority quest reward.
    ///
    /// # TODO — Implementation
    /// 1. Require `user.require_auth()`.
    /// 2. Call `is_claimable` — return 0 if not approved.
    /// 3. Mark `QuestKey::Claimed(user) = true` (permanent, non-day-gated).
    /// 4. Return reward.
    pub fn claim(env: Env, user: Address, calldata: Vec<soroban_sdk::Val>) -> u32 {
        // TODO: implement — see doc above
        todo!("claim")
    }
}
