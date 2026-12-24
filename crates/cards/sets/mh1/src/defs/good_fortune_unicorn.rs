use crate::helpers::*;
use crate::ids::GOOD_FORTUNE_UNICORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Good-Fortune Unicorn: Whenever another creature you control enters, put a +1/+1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOOD_FORTUNE_UNICORN,
        "Good-Fortune Unicorn",
        "{1}{G}{W}",
        &["Unicorn"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            another_creature_enters(),
            vec![],
            // The entering creature is the first (and only) target index.
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever another creature you control enters, put a +1/+1 counter on that creature.",
        ),
    )
}
