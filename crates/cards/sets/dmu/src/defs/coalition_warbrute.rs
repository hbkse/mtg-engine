use crate::ids::COALITION_WARBRUTE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Coalition Warbrute: Enlist (As this creature attacks, you may tap a nonattacking creature you control without summoning sickness. When you do, add its power to this creature's until end of turn.)
// Trample
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COALITION_WARBRUTE,
        "Coalition Warbrute",
        "{3}{R}",
        &["Minotaur", "Berserker"],
        3,
        4,
    )
    .with_ability(Ability::enlist())
    .with_keywords(&[Keyword::Trample])
}
