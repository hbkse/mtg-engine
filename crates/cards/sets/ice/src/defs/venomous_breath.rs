use crate::ids::VENOMOUS_BREATH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Venomous Breath: Choose target creature. At this turn's next end of combat, destroy all creatures that blocked or were blocked by it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VENOMOUS_BREATH, "Venomous Breath", "{3}{G}").spell(
        vec![TargetSpec::creature()],
        // Rules 603.7b / 509.1h: this turn's next end of combat; "it" is the
        // target as this resolved.
        Effect::delayed(
            DelayedAt::EndOfCombat,
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().blocked_or_blocked_by_this_turn(
                    ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                ),
            )),
        )
        .this_turn(),
    )
}
