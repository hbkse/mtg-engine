use crate::helpers::*;
use crate::ids::ARMORED_ARMADILLO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};

// Armored Armadillo: Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// {3}{W}: This creature gets +X/+0 until end of turn, where X is its toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_ARMADILLO,
        "Armored Armadillo",
        "{W}",
        &["Armadillo"],
        0,
        4,
    )
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Toughness,
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{3}{W}: This creature gets +X/+0 until end of turn, where X is its toughness."),
    )
}
