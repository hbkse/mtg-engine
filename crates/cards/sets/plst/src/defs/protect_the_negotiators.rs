use crate::helpers::*;
use crate::ids::PROTECT_THE_NEGOTIATORS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Protect the Negotiators: Kicker {W} (You may pay an additional {W} as you cast this spell.)
// If this spell was kicked, create a 1/1 white Soldier creature token.
// Counter target spell unless its controller pays {1} for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PROTECT_THE_NEGOTIATORS, "Protect the Negotiators", "{1}{U}")
        .with_ability(Ability::kicker("{W}"))
        .spell(
            vec![TargetSpec::spell()],
            Effect::seq(vec![
                Effect::when(
                    Condition::Kicked,
                    Effect::create_tokens(token("dmu", token_ids::SOLDIER_1_1_WHITE), 1),
                ),
                // Rule 118.12: the amount is counted as the spell resolves.
                Effect::PayOrElse {
                    payer: PlayerRef::ControllerOfTarget(0),
                    cost: ResolutionCost::ManaAmount {
                        amount: count(creatures_you_control()),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(0))),
                },
            ]),
        )
}
