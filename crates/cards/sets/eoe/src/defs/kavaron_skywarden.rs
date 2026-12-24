use crate::ids::KAVARON_SKYWARDEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Kavaron Skywarden: Reach
// Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAVARON_SKYWARDEN,
        "Kavaron Skywarden",
        "{4}{R}",
        &["Kavu", "Soldier"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::void(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, put a +1/+1 counter on this creature."),
    )
}
