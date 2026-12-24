use crate::helpers::*;
use crate::ids::RITES_OF_REFUSAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Rites of Refusal: Discard any number of cards. Counter target spell unless its controller pays {3} for each card discarded this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RITES_OF_REFUSAL, "Rites of Refusal", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: None,
            }
            .named("discarded"),
            unless_paid(
                PlayerRef::ControllerOfTarget(0),
                ResolutionCost::ManaAmount {
                    amount: Amount::Scaled(Box::new(Amount::named("discarded")), 3),
                },
                Effect::counter(0),
            ),
        ]),
    )
}
