use crate::helpers::*;
use crate::ids::RECKONERS_BARGAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Reckoner's Bargain: As an additional cost to cast this spell, sacrifice an artifact or creature.
// You gain life equal to the sacrificed permanent's mana value. Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RECKONERS_BARGAIN, "Reckoner's Bargain", "{1}{B}")
        // Rule 601.2b: an additional cost.
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact_or_creature(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::PaidForCost,
                        what: Aggregate::TotalManaValue,
                    },
                },
                Effect::draw(2),
            ]),
        )
}
