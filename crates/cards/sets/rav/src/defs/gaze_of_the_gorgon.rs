use crate::ids::GAZE_OF_THE_GORGON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Gaze of the Gorgon: ({B/G} can be paid with either {B} or {G}.)
// Regenerate target creature. At this turn's next end of combat, destroy all creatures that blocked or were blocked by it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GAZE_OF_THE_GORGON, "Gaze of the Gorgon", "{3}{B/G}").spell(
        vec![TargetSpec::object(ObjectFilter::creature())],
        Effect::seq(vec![
            Effect::regenerate(Objects::Target(0)),
            // Rules 603.7b-c / 509.1h: this turn's next end of combat; "it"
            // is the target as this resolved.
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::Destroy(Objects::Matching(
                    ObjectFilter::creature().blocked_or_blocked_by_this_turn(
                        ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                    ),
                )),
            )
            .this_turn(),
        ]),
    )
}
