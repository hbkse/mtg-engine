use crate::helpers::*;
use crate::ids::WORTHY_CAUSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};

// Worthy Cause: Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into your hand as it resolves.)
// As an additional cost to cast this spell, sacrifice a creature.
// You gain life equal to the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WORTHY_CAUSE, "Worthy Cause", "{W}")
        .with_ability(Ability::buyback("{2}"))
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalToughness,
                },
            },
        )
}
