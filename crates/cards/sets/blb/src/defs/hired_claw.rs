use crate::helpers::*;
use crate::ids::HIRED_CLAW;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hired Claw: Whenever you attack with one or more Lizards, this creature deals 1 damage to target opponent.
// {1}{R}: Put a +1/+1 counter on this creature. Activate only if an opponent lost life this turn and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIRED_CLAW,
        "Hired Claw",
        "{R}",
        &["Lizard", "Mercenary"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(Who::You, ObjectFilter::creature().subtype("Lizard"), 1),
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you attack with one or more Lizards, this creature deals 1 damage to target opponent."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            condition: Some(Condition::opponent_lost_life_this_turn()),
            text: Some("{1}{R}: Put a +1/+1 counter on this creature. Activate only if an opponent lost life this turn and only once each turn.".to_string()),
            ..ActivatedAbility::new(
                vec![mana("{1}{R}")],
                vec![],
                plus_one_counter(Objects::This),
            )
        }),
    )
}
