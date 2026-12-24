use crate::helpers::*;
use crate::ids::SLOBAD_IRON_GOBLIN;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Red};
use mtg_engine_core::target::ObjectFilter;

// Slobad, Iron Goblin: {T}, Sacrifice an artifact: Add an amount of {R} equal
// to the sacrificed artifact's mana value. Spend this mana only to cast
// artifact spells or activate abilities of artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLOBAD_IRON_GOBLIN,
        "Slobad, Iron Goblin",
        "{2}{R}",
        &["Phyrexian", "Goblin", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::SacrificeMatching(ObjectFilter::permanent().with_type(Artifact).you_control()),
        ],
        Effect::ProduceMana {
            // Rules 605.3b / 608.2h: the sacrificed artifact's mana value, as
            // it last existed.
            mana: ManaProduce::ChoiceCounted {
                options: vec![Red],
                count: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::ManaValue,
                },
            },
            // Rule 106.6.
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(Artifact)),
                // "Artifacts" without a zone are permanents (109.2), not cards elsewhere.
                abilities_of: Some(artifact()),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
