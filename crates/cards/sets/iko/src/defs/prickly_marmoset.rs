use crate::helpers::*;
use crate::ids::PRICKLY_MARMOSET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Prickly Marmoset: First strike
// Whenever you cycle a card, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRICKLY_MARMOSET,
        "Prickly Marmoset",
        "{2}{R}",
        &["Monkey"],
        2,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(you_cycle(), vec![], Effect::pump_self(2, 0))
            .with_text("Whenever you cycle a card, this creature gets +2/+0 until end of turn."),
    )
}
