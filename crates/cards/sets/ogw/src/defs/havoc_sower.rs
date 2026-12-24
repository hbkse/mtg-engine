use crate::helpers::*;
use crate::ids::HAVOC_SOWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Havoc Sower: Devoid (This card has no color.)
// {1}{C}: This creature gets +2/+1 until end of turn. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAVOC_SOWER,
        "Havoc Sower",
        "{3}{B}",
        &["Eldrazi", "Drone"],
        3,
        3,
    )
    .devoid()
    .with_ability(
        Ability::activated(vec![mana("{1}{C}")], vec![], Effect::pump_self(2, 1)).with_text(
            "{1}{C}: This creature gets +2/+1 until end of turn. ({C} represents colorless mana.)",
        ),
    )
}
