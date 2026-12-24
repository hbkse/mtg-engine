use crate::helpers::*;
use crate::ids::ALTAR_OF_DEMENTIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Altar of Dementia: Sacrifice a creature: Target player mills cards equal to the sacrificed creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ALTAR_OF_DEMENTIA, "Altar of Dementia", "{2}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(creatures_you_control())],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Aggregate {
                    over: Objects::PaidForCost,
                    what: Aggregate::TotalPowerAsLastExisted,
                },
            },
        )
        .with_text("Sacrifice a creature: Target player mills cards equal to the sacrificed creature's power."),
    )
}
