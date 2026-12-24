use crate::ids::GOSTA_DIRK;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;

// Gosta Dirk: First strike
// Creatures with islandwalk can be blocked as though they didn't have islandwalk.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOSTA_DIRK,
        "Gosta Dirk",
        "{3}{W}{W}{U}{U}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::Static(
        Restriction::can_be_blocked_as_though_without(Keyword::Islandwalk),
    ))
}
