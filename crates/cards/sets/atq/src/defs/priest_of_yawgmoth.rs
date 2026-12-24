use crate::helpers::*;
use crate::ids::PRIEST_OF_YAWGMOTH;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Priest of Yawgmoth: {T}, Sacrifice an artifact: Add an amount of {B} equal to the sacrificed artifact's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIEST_OF_YAWGMOTH,
        "Priest of Yawgmoth",
        "{1}{B}",
        &["Phyrexian", "Human", "Cleric"],
        1,
        2,
    )
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            ),
        ],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![ManaType::Black],
            count: Amount::Quantity {
                of: Objects::PermanentsPaidForCost,
                what: Quantity::ManaValue,
            },
        }),
    ))
}
