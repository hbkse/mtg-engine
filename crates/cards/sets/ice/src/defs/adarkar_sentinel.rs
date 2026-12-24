use crate::helpers::*;
use crate::ids::ADARKAR_SENTINEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Adarkar Sentinel: {1}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADARKAR_SENTINEL,
        "Adarkar Sentinel",
        "{5}",
        &["Soldier"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(vec![mana("{1}")], vec![], Effect::pump_self(0, 1))
            .with_text("{1}: This creature gets +0/+1 until end of turn."),
    )
}
