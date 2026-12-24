use crate::helpers::*;
use crate::ids::TWISTED_SPIDER_CLONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;

// Twisted Spider-Clone: When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWISTED_SPIDER_CLONE,
        "Twisted Spider-Clone",
        "{3}{G}",
        &["Spider", "Human"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Matching(
            creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        )))
        .with_text("When this creature enters, put a +1/+1 counter on each creature you control with a +1/+1 counter on it."),
    )
}
