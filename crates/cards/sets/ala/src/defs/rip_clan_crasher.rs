use crate::ids::RIP_CLAN_CRASHER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Rip-Clan Crasher: Haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIP_CLAN_CRASHER,
        "Rip-Clan Crasher",
        "{R}{G}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
}
