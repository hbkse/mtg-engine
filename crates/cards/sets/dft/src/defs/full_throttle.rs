use crate::ids::FULL_THROTTLE;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Full Throttle: After this main phase, there are two additional combat phases.
// At the beginning of each combat this turn, untap all creatures that attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FULL_THROTTLE, "Full Throttle", "{4}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 500.8: two additional combat phases after this phase.
            Effect::additional_combat_phase(),
            Effect::additional_combat_phase(),
            // Rule 603.7b: a delayed triggered ability that triggers at the
            // beginning of each combat this turn.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::step_begins(
                    Step::BeginningOfCombat,
                    Who::Any,
                ))),
                Effect::Untap(Objects::Matching(
                    ObjectFilter::creature().attacked_this_turn(),
                )),
            ),
        ]),
    )
}
