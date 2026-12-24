use crate::ids::BATTLE_PLAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Battle Plan: At the beginning of combat on your turn, target creature you control gets +2/+0 until end of turn.
// Basic landcycling {1}{R} ({1}{R}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BATTLE_PLAN, "Battle Plan", "{3}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::creature().you_control()],
                Effect::pump(0, 2, 0),
            )
            .with_text("At the beginning of combat on your turn, target creature you control gets +2/+0 until end of turn."),
        )
        .with_ability(Ability::typecycling("Basic land", "{1}{R}"))
}
