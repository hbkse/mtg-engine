use crate::helpers::{creatures_you_control, mana};
use crate::ids::WATER_TRIBE_CAPTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Water Tribe Captain: {5}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATER_TRIBE_CAPTAIN,
        "Water Tribe Captain",
        "{2}{W}",
        &["Human", "Soldier", "Ally"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}")],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{5}: Creatures you control get +1/+1 until end of turn."),
    )
}
