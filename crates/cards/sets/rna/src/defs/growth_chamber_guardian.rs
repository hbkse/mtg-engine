use crate::helpers::*;
use crate::ids::GROWTH_CHAMBER_GUARDIAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Growth-Chamber Guardian: {2}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
// Whenever one or more +1/+1 counters are put on this creature, you may search your library for a card named Growth-Chamber Guardian, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROWTH_CHAMBER_GUARDIAN,
        "Growth-Chamber Guardian",
        "{1}{G}",
        &["Elf", "Crab", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{G}")], vec![], Effect::adapt(2))
            .with_text("{2}{G}: Adapt 2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().named("Growth-Chamber Guardian"),
                    1,
                    CardDestination::Hand,
                )),
            },
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature, you may search your library for a card named Growth-Chamber Guardian, reveal it, put it into your hand, then shuffle."),
    )
}
