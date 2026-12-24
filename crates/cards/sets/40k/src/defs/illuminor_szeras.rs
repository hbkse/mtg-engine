use crate::helpers::*;
use crate::ids::ILLUMINOR_SZERAS;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;

// Illuminor Szeras: Secrets of the Soul — {T}, Sacrifice another creature: Add an amount of {B} equal to the sacrificed creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUMINOR_SZERAS,
        "Illuminor Szeras",
        "{2}{B}",
        &["Necron"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(creatures_you_control().other()),
        ],
        // Rule 608.2h: its mana value as it last existed on the battlefield.
        Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![ManaType::Black],
            count: Amount::Quantity {
                of: Objects::PermanentsPaidForCost,
                what: Quantity::ManaValue,
            },
        }),
    ))
}
