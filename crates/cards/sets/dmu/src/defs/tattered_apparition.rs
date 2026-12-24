use crate::helpers::*;
use crate::ids::TATTERED_APPARITION;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tattered Apparition: Flying
// {1}{B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TATTERED_APPARITION,
        "Tattered Apparition",
        "{3}{B}",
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
