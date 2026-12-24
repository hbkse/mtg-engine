use crate::ids::CHILD_OF_THE_VOLCANO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Child of the Volcano: Trample
// At the beginning of your end step, if you descended this turn, put a +1/+1 counter on this creature. (You descended if a permanent card was put into your graveyard from anywhere.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHILD_OF_THE_VOLCANO,
        "Child of the Volcano",
        "{3}{R}",
        &["Elemental"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::descended_this_turn(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("At the beginning of your end step, if you descended this turn, put a +1/+1 counter on this creature."),
    )
}
