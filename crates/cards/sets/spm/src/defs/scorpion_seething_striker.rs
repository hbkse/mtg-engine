use crate::ids::SCORPION_SEETHING_STRIKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Scorpion, Seething Striker: Deathtouch
// At the beginning of your end step, if a creature died this turn, target creature you control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORPION_SEETHING_STRIKER,
        "Scorpion, Seething Striker",
        "{3}{B}",
        &["Scorpion", "Human", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::creature_died_this_turn(),
            vec![TargetSpec::creature().you_control()],
            Effect::connive_objects(Objects::Target(0)),
        )
        .with_text("At the beginning of your end step, if a creature died this turn, target creature you control connives."),
    )
}
