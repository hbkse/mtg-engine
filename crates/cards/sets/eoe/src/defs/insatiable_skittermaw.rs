use crate::ids::INSATIABLE_SKITTERMAW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Insatiable Skittermaw: Menace (This creature can't be blocked except by two or more creatures.)
// Void — At the beginning of your end step, if a nonland permanent left the battlefield this turn or a spell was warped this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSATIABLE_SKITTERMAW,
        "Insatiable Skittermaw",
        "{2}{B}",
        &["Insect", "Horror"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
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
