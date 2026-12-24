use crate::ids::ARENA_ATHLETE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arena Athlete: Heroic — Whenever you cast a spell that targets this creature, target creature an opponent controls can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARENA_ATHLETE, "Arena Athlete", "{1}{R}", &["Human"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text("Heroic — Whenever you cast a spell that targets this creature, target creature an opponent controls can't block this turn."),
        )
}
