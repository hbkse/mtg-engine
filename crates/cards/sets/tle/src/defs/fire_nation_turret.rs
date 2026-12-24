use crate::helpers::*;
use crate::ids::FIRE_NATION_TURRET;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Fire Nation Turret: At the beginning of combat on your turn, up to one target creature gets +2/+0 and gains firebending 2 until end of turn.
// {R}: Put a charge counter on this artifact.
// Remove fifty charge counters from this artifact: It deals 50 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIRE_NATION_TURRET, "Fire Nation Turret", "{2}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 0),
                    Effect::gain_ability(Objects::Target(0), Ability::firebending(2)),
                ]),
            )
            .with_text("At the beginning of combat on your turn, up to one target creature gets +2/+0 and gains firebending 2 until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("{R}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: named("charge"),
                    count: 50,
                }],
                vec![TargetSpec::any_target()],
                Effect::damage(50, 0),
            )
            .with_text("Remove fifty charge counters from this artifact: It deals 50 damage to any target."),
        )
}
