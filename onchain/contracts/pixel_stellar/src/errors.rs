//! Contract error codes for PixelStellar.
//!
//! Soroban returns errors as u32 status codes. Keeping them in one place makes
//! client-side decoding straightforward.

use soroban_sdk::contracterror;

#[contracterror]
#[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    // ── Authorisation ──────────────────────────────────────────────────────
    NotHost = 1,
    NotLeaderOrHost = 2,
    NotFactionLeader = 3,

    // ── Game state ─────────────────────────────────────────────────────────
    GameEnded = 10,
    GameNotStarted = 11,

    // ── Pixel placement ────────────────────────────────────────────────────
    PixelNotAvailable = 20,
    PositionOutOfBounds = 21,
    ColorOutOfBounds = 22,
    TimestampTooFarBehind = 23,
    TimestampTooFarAhead = 24,
    PositionsColorsMismatch = 25,
    NotEnoughExtraPixels = 26,

    // ── Factions ───────────────────────────────────────────────────────────
    FactionNotJoinable = 30,
    FactionDoesNotExist = 31,
    UserAlreadyInFaction = 32,
    FactionZeroNotChangeable = 33,

    // ── Quests ─────────────────────────────────────────────────────────────
    QuestUnavailable = 40,
    InvalidDailyQuestsCount = 41,
    DailyQuestsAlreadySet = 42,

    // ── NFT ────────────────────────────────────────────────────────────────
    NftContractAlreadySet = 50,
    NftWidthOutOfBounds = 51,
    NftHeightOutOfBounds = 52,
    NftPositionOutOfBounds = 53,
    AlreadyLiked = 54,

    // ── Templates ──────────────────────────────────────────────────────────
    TemplatePositionOutOfBounds = 60,
    TemplateWidthOutOfBounds = 61,
    TemplateHeightOutOfBounds = 62,
    TemplateAlreadyCompleted = 63,
    TemplateHashMismatch = 64,
    TemplateImageSizeMismatch = 65,
    TemplateIdOutOfBounds = 66,
    TemplateHasReward = 67,
    TemplateHasNoReward = 68,
    InsufficientFunds = 69,

    // ── Day / timing ───────────────────────────────────────────────────────
    DayHasNotPassed = 70,

    // ── Canvas ─────────────────────────────────────────────────────────────
    CanvasAlreadyExists = 80,
    CanvasDoesNotExist = 81,
}
