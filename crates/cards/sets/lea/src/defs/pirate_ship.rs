use crate::helpers::*;
use crate::ids::PIRATE_SHIP;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pirate Ship: This creature can't attack unless defending player controls an Island.
// {T}: This creature deals 1 damage to any target.
// When you control no Islands, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIRATE_SHIP,
        "Pirate Ship",
        "{4}{U}",
        &["Human", "Pirate"],
        4,
        3,
    )
    // Rule 508.1c.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}: This creature deals 1 damage to any target."),
    )
    .with_ability(
        // Rule 603.8: a state trigger.
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(control_at_least(
                ObjectFilter::permanent().subtype("Island").you_control(),
                1,
            )))),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When you control no Islands, sacrifice this creature."),
    )
}
