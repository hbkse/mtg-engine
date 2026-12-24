use crate::helpers::*;
use crate::ids::KNIGHT_OF_THE_SKYWARD_EYE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Knight of the Skyward Eye: {3}{G}: This creature gets +3/+3 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_THE_SKYWARD_EYE,
        "Knight of the Skyward Eye",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        )
        .activate_only_once_each_turn()
        .with_text(
            "{3}{G}: This creature gets +3/+3 until end of turn. Activate only once each turn.",
        ),
    )
}
