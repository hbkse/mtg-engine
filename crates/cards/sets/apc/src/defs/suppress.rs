use crate::ids::SUPPRESS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Suppress: Target player exiles all cards from their hand face down. At the beginning of the end step of that player's next turn, that player returns those cards to their hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SUPPRESS, "Suppress", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Rule 406.3: face down.
            Effect::ExileFaceDown(Objects::Matching(
                ObjectFilter::card_in_hand().controlled_by_target(0),
            ))
            .named("exiled"),
            // Rule 603.7c: the cards exiled now.
            Effect::delayed(
                DelayedAt::StepOfNextTurnOf(Step::End, PlayerRef::Target(0)),
                Effect::ReturnToHand(Objects::named("exiled")),
            ),
        ]),
    )
}
