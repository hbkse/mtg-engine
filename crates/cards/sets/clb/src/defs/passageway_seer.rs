use crate::ids::PASSAGEWAY_SEER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Passageway Seer: Lifelink
// When this creature enters, you take the initiative.
// At the beginning of your end step, if you have the initiative, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PASSAGEWAY_SEER, "Passageway Seer", "{3}{B}", &["Tiefling", "Warlock"], 2, 2)
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::when_enters(Effect::take_the_initiative())
            .with_text("When this creature enters, you take the initiative."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::you_have_the_initiative(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("At the beginning of your end step, if you have the initiative, put a +1/+1 counter on this creature."),
    )
}
