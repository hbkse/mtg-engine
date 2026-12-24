use crate::helpers::*;
use crate::ids::INKRISE_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Inkrise Infiltrator: Flying
// {3}{B}: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INKRISE_INFILTRATOR,
        "Inkrise Infiltrator",
        "{1}{B}",
        &["Human", "Ninja"],
        1,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![mana("{3}{B}")], vec![], Effect::pump_self(2, 2))
            .with_text("{3}{B}: This creature gets +2/+2 until end of turn."),
    )
}
