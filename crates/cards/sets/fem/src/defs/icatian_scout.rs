use crate::helpers::*;
use crate::ids::ICATIAN_SCOUT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Icatian Scout: {1}, {T}: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICATIAN_SCOUT,
        "Icatian Scout",
        "{W}",
        &["Human", "Soldier", "Scout"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{1}, {T}: Target creature gains first strike until end of turn."),
    )
}
