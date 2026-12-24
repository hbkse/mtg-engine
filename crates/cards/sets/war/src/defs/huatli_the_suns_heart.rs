use crate::helpers::*;
use crate::ids::HUATLI_THE_SUNS_HEART;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Huatli, the Sun's Heart: Each creature you control assigns combat damage equal to its toughness rather than its power.
// −3: You gain life equal to the greatest toughness among creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        HUATLI_THE_SUNS_HEART,
        "Huatli, the Sun's Heart",
        "{2}{G/W}",
        "Huatli",
        7,
    )
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::AssignCombatDamageByToughness {
            filter: creatures_you_control(),
        },
    ))
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestToughness,
                },
            },
        )
        .with_text(
            "−3: You gain life equal to the greatest toughness among creatures you control.",
        ),
    )
}
