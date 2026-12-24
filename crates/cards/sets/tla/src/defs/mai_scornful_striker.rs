use crate::helpers::*;
use crate::ids::MAI_SCORNFUL_STRIKER;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;

// Mai, Scornful Striker: First strike
// Whenever a player casts a noncreature spell, they lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAI_SCORNFUL_STRIKER,
        "Mai, Scornful Striker",
        "{1}{B}",
        &["Human", "Noble", "Ally"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, noncreature_spell()),
            vec![],
            lose(2, PlayerRef::Triggering),
        )
        .with_text("Whenever a player casts a noncreature spell, they lose 2 life."),
    )
}
