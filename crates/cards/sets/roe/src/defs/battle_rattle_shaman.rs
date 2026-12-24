use crate::ids::BATTLE_RATTLE_SHAMAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Battle-Rattle Shaman: At the beginning of combat on your turn, you may have target creature get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLE_RATTLE_SHAMAN,
        "Battle-Rattle Shaman",
        "{3}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::step_begins(Step::BeginningOfCombat, Who::You),
        vec![TargetSpec::creature()],
        Effect::Optional {
            effect: Box::new(Effect::pump(0, 2, 0)),
        },
    ).with_text("At the beginning of combat on your turn, you may have target creature get +2/+0 until end of turn."))
}
