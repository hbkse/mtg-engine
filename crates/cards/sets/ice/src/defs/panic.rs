use crate::ids::PANIC;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Panic: Cast this spell only during combat before blockers are declared. Target creature can't block this turn. Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PANIC, "Panic", "{R}")
        // Rule 506.8b.
        .with_ability(Ability::CastOnly(Condition::DuringCombat {
            before_blockers: true,
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                Effect::Delayed {
                    at: DelayedAt::NextUpkeep,
                    effect: Box::new(Effect::draw(1)),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
}
