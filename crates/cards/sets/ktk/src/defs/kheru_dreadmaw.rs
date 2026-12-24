use crate::helpers::*;
use crate::ids::KHERU_DREADMAW;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Kheru Dreadmaw: Defender
// {1}{G}, Sacrifice another creature: You gain life equal to the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KHERU_DREADMAW,
        "Kheru Dreadmaw",
        "{4}{B}",
        &["Zombie", "Crocodile"],
        4,
        4,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{G}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("{1}{G}, Sacrifice another creature: You gain life equal to the sacrificed creature's toughness."),
    )
}
