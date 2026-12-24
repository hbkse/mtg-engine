use crate::ids::GHOR_CLAN_WRECKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Ghor-Clan Wrecker: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// Menace (This creature can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHOR_CLAN_WRECKER,
        "Ghor-Clan Wrecker",
        "{3}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::riot())
    .with_keywords(&[Keyword::Menace])
}
