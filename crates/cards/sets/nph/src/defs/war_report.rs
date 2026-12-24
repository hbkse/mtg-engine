use crate::helpers::*;
use crate::ids::WAR_REPORT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// War Report: You gain life equal to the number of creatures on the battlefield plus the number of artifacts on the battlefield.
pub fn card() -> CardDefinition {
    // An artifact creature counts once in each number.
    let creatures = count(ObjectFilter::creature());
    let artifacts = count(ObjectFilter::permanent().with_type(CardType::Artifact));
    CardDefinition::instant(WAR_REPORT, "War Report", "{3}{W}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::Minus(
                Box::new(creatures),
                Box::new(Amount::Scaled(Box::new(artifacts), -1)),
            ),
        },
    )
}
