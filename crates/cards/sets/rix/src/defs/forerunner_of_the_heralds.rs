use crate::helpers::*;
use crate::ids::FORERUNNER_OF_THE_HERALDS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Forerunner of the Heralds: When this creature enters, you may search your library for a Merfolk card, reveal it, then shuffle and put that card on top.
// Whenever another Merfolk you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORERUNNER_OF_THE_HERALDS,
        "Forerunner of the Heralds",
        "{3}{G}",
        &["Merfolk", "Scout"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Merfolk"),
                    1,
                    CardDestination::TopOfLibrary,
                )),
            },
        )
        .with_text("When this creature enters, you may search your library for a Merfolk card, reveal it, then shuffle and put that card on top."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Merfolk")
                    .you_control()
                    .other(),
            ),
            vec![],
            put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
        )
        .with_text("Whenever another Merfolk you control enters, put a +1/+1 counter on this creature."),
    )
}
