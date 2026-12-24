use crate::helpers::*;
use crate::ids::BENTHIC_BIOMANCER;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Benthic Biomancer: {1}{U}: Adapt 1. (If this creature has no +1/+1 counters on it, put a +1/+1 counter on it.)
// Whenever one or more +1/+1 counters are put on this creature, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENTHIC_BIOMANCER,
        "Benthic Biomancer",
        "{U}",
        &["Merfolk", "Wizard", "Mutant"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::Mana(cost("{1}{U}"))], vec![], Effect::adapt(1))
            .with_text("{1}{U}: Adapt 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::counters_put(
                ObjectFilter::attached_self(),
                CounterKind::PlusOnePlusOne,
                Who::Any,
            ),
            vec![],
            loot(),
        )
        .with_text("Whenever one or more +1/+1 counters are put on this creature, draw a card, then discard a card."),
    )
}
