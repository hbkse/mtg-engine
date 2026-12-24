use crate::ids::TYRANNIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Tyrannize: Target player discards their hand unless they pay 7 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TYRANNIZE, "Tyrannize", "{3}{B/R}{B/R}").spell(
        vec![TargetSpec::player()],
        // Rule 118.12a: "unless that player pays".
        Effect::PayOrElse {
            payer: PlayerRef::Target(0),
            cost: ResolutionCost::Life {
                amount: Amount::Fixed(7),
            },
            then: None,
            otherwise: Some(Box::new(Effect::Discard {
                player: PlayerRef::Target(0),
                count: None,
            })),
        },
    )
}
