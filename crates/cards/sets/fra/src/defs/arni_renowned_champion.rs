use crate::helpers::*;
use crate::ids::ARNI_RENOWNED_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Arni, Renowned Champion: Trample. Whenever another creature you control enters, Arni gets +X/+0 until end of turn, where X is that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARNI_RENOWNED_CHAMPION,
        "Arni, Renowned Champion",
        "{3}{R}",
        &["Human", "Berserker"],
        1,
        5,
    )
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other()),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::at_least_zero(Amount::Quantity { of: Objects::Triggering, what: Quantity::Power }),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever another creature you control enters, Arni gets +X/+0 until end of turn, where X is that creature's power."),
    )
}
