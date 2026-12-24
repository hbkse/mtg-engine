use crate::helpers::*;
use crate::ids::ESSENCE_HARVEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Essence Harvest: Target player loses X life and you gain X life, where X is the greatest power among creatures you control.
pub fn card() -> CardDefinition {
    let x = || Amount::Aggregate {
        over: Objects::Matching(creatures_you_control()),
        what: Aggregate::GreatestPower,
    };
    CardDefinition::sorcery(ESSENCE_HARVEST, "Essence Harvest", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: x(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: x(),
            },
        ]),
    )
}
