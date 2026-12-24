use crate::helpers::*;
use crate::ids::SIEGE_VETERAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Siege Veteran: At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
// Whenever another nontoken Soldier you control dies, create a 1/1 colorless Soldier artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIEGE_VETERAN,
        "Siege Veteran",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(creatures_you_control())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent()
                    .subtype("Soldier")
                    .you_control()
                    .token(false)
                    .other(),
            ),
            vec![],
            Effect::create_tokens(token("bro", token_ids::SOLDIER_1_1_COLORLESS), 1),
        )
        .with_text("Whenever another nontoken Soldier you control dies, create a 1/1 colorless Soldier artifact creature token."),
    )
}
