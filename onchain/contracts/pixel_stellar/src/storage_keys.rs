//! Soroban persistent-storage key definitions for PixelStellar.
//!
//! Soroban uses typed enum keys. All game-wide singleton values use instance
//! storage (cheap, same TTL as the contract instance). Per-entity values use
//! persistent storage with an explicit TTL extension on every write.

use soroban_sdk::contracttype;

/// Keys for contract-level instance storage (singletons).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InstanceKey {
    Host,
    CanvasWidth,
    CanvasHeight,
    TotalPixels,
    TimeBetweenPixels,
    TimeBetweenMemberPixels,
    ColorCount,
    DailyNewColorsCount,
    CreationTime,
    EndTime,
    DayIndex,
    StartDayTime,
    DailyQuestsCount,
    MainQuestsCount,
    FactionsCount,
    ChainFactionsCount,
    NftContract,
    FactionTemplatesCount,
    ChainFactionTemplatesCount,
    TemplatesCount,
    Devmode,
}

/// Keys for per-entity persistent storage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    // Canvas pixels
    Pixel(u32),

    // Color palette
    ColorPalette(u32),

    // Votable colors: (color_index, day_index)
    VotableColor(u32, u32),
    VotableColorsCount(u32),

    // Vote tracking: (color_index, day_index)
    ColorVotes(u32, u32),
    // Per-user vote: (user_address_bytes, day_index) — encode address as bytes
    UserVote(soroban_sdk::Address, u32),

    // Pixel timing: user address
    LastPlacedTime(soroban_sdk::Address),
    ExtraPixels(soroban_sdk::Address),

    // Factions
    Faction(u32),
    UserFaction(soroban_sdk::Address),
    UserFactionMeta(soroban_sdk::Address),
    ChainFaction(u32),
    UserChainFaction(soroban_sdk::Address),
    UserChainFactionMeta(soroban_sdk::Address),

    // Quests
    DailyQuest(u32, u32),   // (day_index, quest_id)
    MainQuest(u32),          // quest_id

    // User pixel stats: (day_index, user, color_index)
    UserPixelsPlaced(u32, soroban_sdk::Address, u32),

    // NFT
    LikedNft(soroban_sdk::Address, u128),

    // Templates
    Template(u32),
    TemplateCompleted(u32),
    FactionTemplate(u32),
    ChainFactionTemplate(u32),
}
