use crate::helpers::*;
use crate::ids::MAW_OF_KOZILEK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Maw of Kozilek: Devoid (This card has no color.)
// {C}: This creature gets +2/-2 until end of turn. ({C} represents colorless mana.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAW_OF_KOZILEK,
        "Maw of Kozilek",
        "{3}{R}",
        &["Eldrazi", "Drone"],
        2,
        5,
    )
    .devoid()
    .with_ability(
        Ability::activated(vec![mana("{C}")], vec![], Effect::pump_self(2, -2)).with_text(
            "{C}: This creature gets +2/-2 until end of turn. ({C} represents colorless mana.)",
        ),
    )
}
