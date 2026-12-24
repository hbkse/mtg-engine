use crate::ids::WARREN_TORCHMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Warren Torchmaster: At the beginning of combat on your turn, you may blight 1. When you do, target creature gains haste until end of turn. (To blight 1, put a -1/-1 counter on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARREN_TORCHMASTER,
        "Warren Torchmaster",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            // Rule 603.12: "When you do" is a reflexive triggered ability.
            Effect::may_blight(
                1,
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(Effect::gain_keyword(Objects::Target(0), Keyword::Haste)),
                },
            ),
        )
        .with_text("At the beginning of combat on your turn, you may blight 1. When you do, target creature gains haste until end of turn."),
    )
}
