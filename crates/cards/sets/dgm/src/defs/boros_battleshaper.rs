use crate::ids::BOROS_BATTLESHAPER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Boros Battleshaper: At the beginning of each combat, up to one target creature attacks or blocks this combat if able and up to one target creature can't attack or block this combat.
pub fn card() -> CardDefinition {
    // Rule 511.2: "this combat" ends the effects with the combat.
    let this_combat = |what: Objects, restriction: Restriction| {
        Effect::UntilEndOfCombat(Box::new(Effect::restrict(what, restriction)))
    };
    CardDefinition::creature(
        BOROS_BATTLESHAPER,
        "Boros Battleshaper",
        "{5}{R}{W}",
        &["Minotaur", "Soldier"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![
                TargetSpec::creature().up_to(Amount::Fixed(1)),
                TargetSpec::creature()
                    .up_to(Amount::Fixed(1))
                    .separate_word(),
            ],
            Effect::seq(vec![
                this_combat(Objects::Target(0), Restriction::AttacksEachCombatIfAble),
                this_combat(Objects::Target(0), Restriction::BlocksIfAble),
                this_combat(Objects::Target(1), Restriction::CantAttackOrBlock),
            ]),
        )
        .with_text("At the beginning of each combat, up to one target creature attacks or blocks this combat if able and up to one target creature can't attack or block this combat."),
    )
}
