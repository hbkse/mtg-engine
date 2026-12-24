use crate::helpers::*;
use crate::ids::SOLDEVI_ADNATE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Soldevi Adnate: {T}, Sacrifice a black or artifact creature: Add an amount of {B} equal to the sacrificed creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLDEVI_ADNATE,
        "Soldevi Adnate",
        "{1}{B}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(ObjectFilter::creature().you_control().any_of(vec![
                ObjectFilter::creature().color(Color::Black),
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
            ])),
        ],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![ManaType::Black],
            count: Amount::Quantity {
                of: Objects::PaidForCost,
                what: Quantity::ManaValue,
            },
        }),
    ))
}
