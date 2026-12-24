use crate::helpers::*;
use crate::ids::DAZZLING_BEAUTY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Dazzling Beauty: Cast this spell only during the declare blockers step.
// Target unblocked attacking creature becomes blocked. (This spell works on creatures that can't be blocked.)
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DAZZLING_BEAUTY, "Dazzling Beauty", "{2}{W}")
        .with_ability(Ability::CastOnly(Condition::DuringStep(
            Step::DeclareBlockers,
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().unblocked(),
            )],
            Effect::seq(vec![
                Effect::BecomeBlocked(Objects::Target(0)),
                draw_next_upkeep(),
            ]),
        )
}
