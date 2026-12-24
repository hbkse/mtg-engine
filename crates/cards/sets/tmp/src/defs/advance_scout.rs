use crate::helpers::*;
use crate::ids::ADVANCE_SCOUT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Advance Scout: First strike
// {W}: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADVANCE_SCOUT,
        "Advance Scout",
        "{1}{W}",
        &["Human", "Soldier", "Scout"],
        1,
        1,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{W}: Target creature gains first strike until end of turn."),
    )
}
