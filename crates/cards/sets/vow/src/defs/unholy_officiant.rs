use crate::helpers::*;
use crate::ids::UNHOLY_OFFICIANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Unholy Officiant: Vigilance
// {4}{W}: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNHOLY_OFFICIANT,
        "Unholy Officiant",
        "{W}",
        &["Vampire", "Cleric"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{4}{W}")],
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("{4}{W}: Put a +1/+1 counter on this creature."),
    )
}
