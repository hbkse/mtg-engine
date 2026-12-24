use crate::helpers::*;
use crate::ids::FAILED_FORDING;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Failed Fording: Return target nonland permanent to its owner's hand. If you control a Desert, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAILED_FORDING, "Failed Fording", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::when(
                you_control_one(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Desert")
                        .you_control(),
                ),
                Effect::surveil(1),
            ),
        ]),
    )
}
