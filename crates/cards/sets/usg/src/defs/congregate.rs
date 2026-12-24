use crate::helpers::*;
use crate::ids::CONGREGATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Congregate: Target player gains 2 life for each creature on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONGREGATE, "Congregate", "{3}{W}").spell(
        vec![TargetSpec::player()],
        Effect::GainLife {
            player: PlayerRef::Target(0),
            amount: Amount::Scaled(Box::new(count(ObjectFilter::creature())), 2),
        },
    )
}
