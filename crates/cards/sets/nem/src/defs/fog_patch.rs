use crate::ids::FOG_PATCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Fog Patch: Cast this spell only during the declare blockers step.
// Attacking creatures become blocked. (This spell works on creatures that can't be blocked.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOG_PATCH, "Fog Patch", "{1}{G}")
        .with_ability(Ability::CastOnly(Condition::DuringStep(
            Step::DeclareBlockers,
        )))
        // Rule 509.1h.
        .spell(
            vec![],
            Effect::BecomeBlocked(Objects::Matching(ObjectFilter::creature().attacking())),
        )
}
