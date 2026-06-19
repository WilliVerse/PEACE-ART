//! Data types used across the PixelStellar contract.
//!
//! Ported from Cairo structs in art_peace.cairo and related modules.

use soroban_sdk::{contracttype, Address, String};

/// A single pixel on the canvas, tracking its color and the address that last placed it.
///
/// Stellar storage note: store as a persistent entry keyed by canvas position (u32).
/// Key: DataKey::Pixel(pos), Value: Pixel
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pixel {
    /// Color index into the active color palette (0-based)
    pub color: u32,
    /// Address of the user who last painted this pixel
    pub owner: Address,
}

/// An on-chain faction that groups users together for collaborative painting.
///
/// Factions are created by the host. Members share a pixel allocation that recharges
/// over time, giving the faction bonus placement capacity.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Faction {
    /// Short display name (max 31 bytes to fit in one Stellar Symbol)
    pub name: String,
    /// Address of the current faction leader (can transfer leadership)
    pub leader: Address,
    /// Whether non-invited users may freely join this faction
    pub joinable: bool,
    /// How many bonus pixels members share per recharge cycle
    pub allocation: u32,
}

/// A cross-chain faction representing participants from another blockchain.
///
/// Used for bridged participation where the canonical identity is managed off-chain
/// and only a name is tracked on Stellar.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChainFaction {
    /// Identifier matching the source-chain faction name
    pub name: String,
}

/// Per-member metadata tracking placement history inside a faction.
///
/// Stored per (member address, faction type) pair so each member's cooldown is
/// tracked independently.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MemberMetadata {
    /// Ledger timestamp of the last time this member used faction pixels
    pub member_placed_time: u64,
    /// Remaining faction pixels from the previous cycle (0 if fully consumed)
    pub member_pixels: u32,
}

/// Compact NFT mint parameters submitted by the user.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NFTMintParams {
    /// Top-left corner position on the canvas (row-major index)
    pub position: u32,
    pub width: u32,
    pub height: u32,
    /// Human-readable name for the NFT
    pub name: String,
}

/// Full on-chain metadata for a minted canvas NFT.
///
/// Stored immutably on first mint and referenced by token ID in the NFT contract.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NFTMetadata {
    pub position: u32,
    pub width: u32,
    pub height: u32,
    pub name: String,
    /// SHA-256 hash of the pixel data at mint time (hex string)
    pub image_hash: String,
    /// Stellar ledger sequence number at mint time
    pub block_number: u32,
    /// Game day index when the NFT was minted
    pub day_index: u32,
    /// Address that called mint
    pub minter: Address,
}

/// Template metadata for community art templates.
///
/// Templates define a region of the canvas that the community should fill with
/// a specific pixel pattern. An optional token reward incentivises completion.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TemplateMetadata {
    /// Poseidon (or SHA-256 on Stellar) hash of the expected pixel array
    pub hash: String,
    pub name: String,
    /// Top-left position on the canvas
    pub position: u32,
    pub width: u32,
    pub height: u32,
    /// Token amount rewarded on completion (0 = no reward)
    pub reward: i128,
    /// SAC (Stellar Asset Contract) address for the reward token
    pub reward_token: Address,
    /// Address of the user who created this template
    pub creator: Address,
}

/// Template metadata scoped to a specific on-chain faction.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FactionTemplateMetadata {
    pub faction_id: u32,
    pub hash: String,
    pub position: u32,
    pub width: u32,
    pub height: u32,
}

/// Constructor / initialisation parameters for the PixelStellar contract.
#[contracttype]
#[derive(Clone, Debug)]
pub struct InitParams {
    /// Address that has host-level privileges (award pixels, set timers, etc.)
    pub host: Address,
    pub canvas_width: u32,
    pub canvas_height: u32,
    /// Minimum ledger-seconds between two free pixel placements for one user
    pub time_between_pixels: u64,
    /// Initial RGBA color palette (packed as 0xRRGGBBAA u32 values)
    pub color_palette: soroban_sdk::Vec<u32>,
    /// Colors eligible for daily community voting
    pub votable_colors: soroban_sdk::Vec<u32>,
    /// How many voted colors are promoted to the active palette each day
    pub daily_new_colors_count: u32,
    /// Unix timestamp when the game starts (0 = now)
    pub start_time: u64,
    /// Unix timestamp when the game ends
    pub end_time: u64,
    /// Fixed number of daily quest slots
    pub daily_quests_count: u32,
    /// Enable dev-mode shortcuts (no timing enforcement, etc.)
    pub devmode: bool,
}
