use crate::helpers::*;
use crate::ids::RESOLUTE_VEGGIESAUR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;

// Resolute Veggiesaur: Trample
// Whenever you roll your third die each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESOLUTE_VEGGIESAUR,
        "Resolute Veggiesaur",
        "{2}{G}",
        &["Dinosaur", "Employee"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::rolled_dice(Who::You).nth(3)),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text(
            "Whenever you roll your third die each turn, put a +1/+1 counter on this creature.",
        ),
    )
}
