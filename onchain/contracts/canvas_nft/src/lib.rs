//! # CanvasNFT Contract
//!
//! Soroban port of `nfts/canvas_nft.cairo`.
//! Implements a non-fungible token (NFT) contract for minting rectangular
//! sections of the collaborative canvas as unique on-chain collectibles.
//!
//! ## Soroban NFT approach
//! Soroban does not have a built-in NFT standard equivalent to ERC-721.
//! The recommended approach is to implement transfer/approval logic manually
//! or use the community `soroban-nft` crate when it stabilises.
//! This contract stores ownership and metadata in persistent storage and
//! exposes a minimal NFT interface.

#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

// ─────────────────────────────────────────────────────────────────────────────
// Types
// ─────────────────────────────────────────────────────────────────────────────

/// Immutable metadata stored for each minted NFT.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NFTMetadata {
    pub position: u32,
    pub width: u32,
    pub height: u32,
    pub name: String,
    /// SHA-256 hash of the canvas pixel data at mint time
    pub image_hash: String,
    pub block_number: u32,
    pub day_index: u32,
    pub minter: Address,
}

/// Storage keys for the NFT contract.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NftKey {
    Admin,
    CanvasContract,
    TotalSupply,
    BaseUri,
    // Per-token
    Owner(u128),
    Metadata(u128),
    Approval(u128),
    // Operator approvals: (owner, operator)
    OperatorApproval(Address, Address),
    // Like count per token
    LikeCount(u128),
    // User like status: (user, token_id)
    UserLiked(Address, u128),
}

// ─────────────────────────────────────────────────────────────────────────────
// Contract
// ─────────────────────────────────────────────────────────────────────────────

#[contract]
pub struct CanvasNft;

#[contractimpl]
impl CanvasNft {
    /// Initialise the NFT contract.
    ///
    /// # TODO — Implementation
    /// 1. Require `admin.require_auth()`.
    /// 2. Store admin address and base URI.
    /// 3. Set total supply to 0.
    pub fn initialize(env: Env, admin: Address, base_uri: String) -> Result<(), ()> {
        // TODO: implement
        todo!("initialize")
    }

    /// Set the linked canvas contract (called once by the canvas contract itself).
    ///
    /// # TODO — Implementation
    /// 1. Require admin or caller-is-already-canvas-contract authorisation.
    /// 2. Assert canvas contract is not yet set.
    /// 3. Write `NftKey::CanvasContract = canvas_contract`.
    pub fn set_canvas_contract(env: Env, canvas_contract: Address) -> Result<(), ()> {
        // TODO: implement
        todo!("set_canvas_contract")
    }

    /// Mint a new NFT with the supplied metadata (canvas contract only).
    ///
    /// # TODO — Implementation
    /// 1. Assert `env.current_contract_address()` caller is the linked canvas contract.
    /// 2. Increment `NftKey::TotalSupply` to get the new `token_id`.
    /// 3. Write `NftKey::Owner(token_id) = recipient`.
    /// 4. Write `NftKey::Metadata(token_id) = metadata`.
    /// 5. Emit `Mint { token_id, recipient, metadata }`.
    pub fn mint(env: Env, metadata: NFTMetadata, recipient: Address) -> Result<u128, ()> {
        // TODO: implement — see doc above
        todo!("mint")
    }

    /// Transfer an NFT from one address to another.
    ///
    /// # TODO — Implementation
    /// 1. Require `from.require_auth()`.
    /// 2. Assert `NftKey::Owner(token_id) == from`.
    /// 3. Assert `from != to`.
    /// 4. Clear any existing approval: `NftKey::Approval(token_id) = None`.
    /// 5. Write `NftKey::Owner(token_id) = to`.
    /// 6. Emit `Transfer { from, to, token_id }`.
    pub fn transfer(env: Env, from: Address, to: Address, token_id: u128) -> Result<(), ()> {
        // TODO: implement — see doc above
        todo!("transfer")
    }

    /// Approve a spender to transfer a specific NFT.
    ///
    /// # TODO — Implementation
    /// 1. Require owner authorisation.
    /// 2. Write `NftKey::Approval(token_id) = approved`.
    /// 3. Emit `Approval { owner, approved, token_id }`.
    pub fn approve(env: Env, owner: Address, approved: Address, token_id: u128) -> Result<(), ()> {
        // TODO: implement — see doc above
        todo!("approve")
    }

    /// Approve or revoke an operator for all tokens of the caller.
    ///
    /// # TODO — Implementation
    /// 1. Require `owner.require_auth()`.
    /// 2. Write `NftKey::OperatorApproval(owner, operator) = approved`.
    /// 3. Emit `ApprovalForAll { owner, operator, approved }`.
    pub fn set_approval_for_all(
        env: Env,
        owner: Address,
        operator: Address,
        approved: bool,
    ) -> Result<(), ()> {
        // TODO: implement — see doc above
        todo!("set_approval_for_all")
    }

    /// Return the owner of a given token.
    ///
    /// # TODO — Implementation
    /// Read `NftKey::Owner(token_id)` from persistent storage.
    pub fn owner_of(env: Env, token_id: u128) -> Result<Address, ()> {
        // TODO: env.storage().persistent().get(&NftKey::Owner(token_id))
        todo!("owner_of")
    }

    /// Return the approved spender for a given token (zero address if none).
    ///
    /// # TODO — Implementation
    /// Read `NftKey::Approval(token_id)` from persistent storage.
    pub fn get_approved(env: Env, token_id: u128) -> Option<Address> {
        // TODO: env.storage().persistent().get(&NftKey::Approval(token_id))
        todo!("get_approved")
    }

    /// Return whether an operator is approved for all tokens of an owner.
    ///
    /// # TODO — Implementation
    /// Read `NftKey::OperatorApproval(owner, operator)`.
    pub fn is_approved_for_all(env: Env, owner: Address, operator: Address) -> bool {
        // TODO: env.storage().persistent().get(&NftKey::OperatorApproval(owner, operator)).unwrap_or(false)
        todo!("is_approved_for_all")
    }

    /// Return the full metadata struct for a given token.
    ///
    /// # TODO — Implementation
    /// Read `NftKey::Metadata(token_id)` from persistent storage.
    pub fn get_metadata(env: Env, token_id: u128) -> Result<NFTMetadata, ()> {
        // TODO: env.storage().persistent().get(&NftKey::Metadata(token_id))
        todo!("get_metadata")
    }

    /// Return the image hash for a given token.
    ///
    /// # TODO — Implementation
    /// Call `get_metadata` and return the `image_hash` field.
    pub fn get_image_hash(env: Env, token_id: u128) -> Result<String, ()> {
        // TODO: Self::get_metadata(env, token_id).map(|m| m.image_hash)
        todo!("get_image_hash")
    }

    /// Return the minter address for a given token.
    ///
    /// # TODO — Implementation
    /// Call `get_metadata` and return the `minter` field.
    pub fn get_minter(env: Env, token_id: u128) -> Result<Address, ()> {
        // TODO: Self::get_metadata(env, token_id).map(|m| m.minter)
        todo!("get_minter")
    }

    /// Return the total number of minted NFTs.
    ///
    /// # TODO — Implementation
    /// Read `NftKey::TotalSupply` from instance storage.
    pub fn total_supply(env: Env) -> u128 {
        // TODO: env.storage().instance().get(&NftKey::TotalSupply).unwrap_or(0)
        todo!("total_supply")
    }

    /// Return the base URI prepended to token IDs for metadata lookups.
    ///
    /// # TODO — Implementation
    /// Read `NftKey::BaseUri` from instance storage.
    pub fn get_base_uri(env: Env) -> String {
        // TODO: env.storage().instance().get(&NftKey::BaseUri).unwrap()
        todo!("get_base_uri")
    }

    /// Update the base URI (admin only).
    ///
    /// # TODO — Implementation
    /// 1. Require admin authorisation.
    /// 2. Write `NftKey::BaseUri = new_uri`.
    pub fn set_base_uri(env: Env, admin: Address, new_uri: String) -> Result<(), ()> {
        // TODO: implement
        todo!("set_base_uri")
    }

    /// Increment the like count for an NFT (canvas contract only).
    ///
    /// # TODO — Implementation
    /// Assert caller is the linked canvas contract, then increment
    /// `NftKey::LikeCount(token_id)`.
    pub fn like_nft(env: Env, token_id: u128) -> Result<(), ()> {
        // TODO: implement
        todo!("like_nft")
    }

    /// Decrement the like count for an NFT (canvas contract only).
    ///
    /// # TODO — Implementation
    /// Assert caller is the linked canvas contract, decrement `NftKey::LikeCount(token_id)`.
    pub fn unlike_nft(env: Env, token_id: u128) -> Result<(), ()> {
        // TODO: implement
        todo!("unlike_nft")
    }

    /// Return the total like count for an NFT.
    ///
    /// # TODO — Implementation
    /// Read `NftKey::LikeCount(token_id)` — return 0 if absent.
    pub fn get_like_count(env: Env, token_id: u128) -> u64 {
        // TODO: env.storage().persistent().get(&NftKey::LikeCount(token_id)).unwrap_or(0)
        todo!("get_like_count")
    }
}
