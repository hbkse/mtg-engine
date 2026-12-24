use crate::ids::CAPTURED_BY_THE_CONSULATE;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Captured by the Consulate: Enchant creature you don't control
// Enchanted creature can't attack.
// Whenever an opponent casts a spell, if it has a single target, change the target to enchanted creature if able.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CAPTURED_BY_THE_CONSULATE,
        "Captured by the Consulate",
        "{3}{W}",
        ObjectFilter::creature().opponent_controls(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttack,
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            // Rule 115.7b.
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::spell().with_single_target(),
            },
            vec![],
            Effect::ChangeATargetTo {
                target: Objects::Triggering,
                to: Objects::Attached,
            },
        )
        .with_text("Whenever an opponent casts a spell, if it has a single target, change the target to enchanted creature if able."),
    )
}
