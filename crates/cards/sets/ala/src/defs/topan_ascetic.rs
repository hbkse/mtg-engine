use crate::helpers::*;
use crate::ids::TOPAN_ASCETIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Topan Ascetic: Tap an untapped creature you control: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPAN_ASCETIC,
        "Topan Ascetic",
        "{2}{G}",
        &["Human", "Monk"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control().tapped(false), 1)],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text(
            "Tap an untapped creature you control: This creature gets +1/+1 until end of turn.",
        ),
    )
}
