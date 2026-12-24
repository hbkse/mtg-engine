use crate::helpers::*;
use crate::ids::TEND_THE_PESTS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Tend the Pests: As an additional cost to cast this spell, sacrifice a creature.
// Create X 1/1 black and green Pest creature tokens with "When this token dies, you gain 1 life," where X is the sacrificed creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEND_THE_PESTS, "Tend the Pests", "{B}{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token(
                    "stx",
                    token_ids::PEST_1_1_BLACK_GREEN_WHEN_THIS_CREATURE_DIES,
                ),
                Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            ),
        )
}
