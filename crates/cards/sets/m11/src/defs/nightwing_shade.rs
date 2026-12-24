use crate::helpers::*;
use crate::ids::NIGHTWING_SHADE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nightwing Shade: Flying
// {1}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTWING_SHADE,
        "Nightwing Shade",
        "{4}{B}",
        &["Shade"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![mana("{1}{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{1}{B}: This creature gets +1/+1 until end of turn."),
    )
}
