use crate::helpers::*;
use crate::ids::FERAL_ANIMIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Feral Animist: {3}: This creature gets +X/+0 until end of turn, where X is its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERAL_ANIMIST,
        "Feral Animist",
        "{1}{R}{G}",
        &["Goblin", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                // Rule 107.1b: a negative X is 0.
                power: Amount::at_least_zero(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{3}: This creature gets +X/+0 until end of turn, where X is its power."),
    )
}
