use crate::helpers::*;
use crate::ids::SANGUINE_PRAETOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Sanguine Praetor: {B}, Sacrifice a creature: Destroy each creature with the same mana value as the sacrificed creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANGUINE_PRAETOR,
        "Sanguine Praetor",
        "{6}{B}{B}",
        &["Avatar", "Praetor"],
        7,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::SacrificeMatching(creatures_you_control())],
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().mana_value_amount(
                Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::ManaValue,
                },
            ))),
        )
        .with_text("{B}, Sacrifice a creature: Destroy each creature with the same mana value as the sacrificed creature."),
    )
}
