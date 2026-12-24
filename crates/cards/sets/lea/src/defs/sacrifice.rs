use crate::helpers::*;
use crate::ids::SACRIFICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;

// Sacrifice: As an additional cost to cast this spell, sacrifice a creature.
// Add an amount of {B} equal to the sacrificed creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SACRIFICE, "Sacrifice", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Black],
                count: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::ManaValue,
                },
            }),
        )
}
