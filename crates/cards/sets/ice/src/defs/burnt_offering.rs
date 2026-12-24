use crate::helpers::*;
use crate::ids::BURNT_OFFERING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;

// Burnt Offering: As an additional cost to cast this spell, sacrifice a creature.
// Add X mana in any combination of {B} and/or {R}, where X is the sacrificed creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURNT_OFFERING, "Burnt Offering", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::produce(ManaProduce::any_combination_of(
                Amount::Quantity {
                    of: Objects::PermanentsPaidForCost,
                    what: Quantity::ManaValue,
                },
                vec![ManaType::Black, ManaType::Red],
            )),
        )
}
