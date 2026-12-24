use crate::helpers::*;
use crate::ids::MORBID_CURIOSITY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Morbid Curiosity: As an additional cost to cast this spell, sacrifice an artifact or creature.
// Draw cards equal to the mana value of the sacrificed permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORBID_CURIOSITY, "Morbid Curiosity", "{1}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature(),
        )))
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalManaValue,
                },
            },
        )
}
