use crate::helpers::*;
use crate::ids::PLEDGE_OF_UNITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Pledge of Unity: Put a +1/+1 counter on each creature you control. You gain 1 life for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PLEDGE_OF_UNITY, "Pledge of Unity", "{1}{G}{W}").spell(
        vec![],
        Effect::seq(vec![
            plus_one_counter(Objects::Matching(creatures_you_control())),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(creatures_you_control()),
            },
        ]),
    )
}
