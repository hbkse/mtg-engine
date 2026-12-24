use crate::helpers::*;
use crate::ids::GENEROUS_PUP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Generous Pup: Vigilance
// Whenever one or more +1/+1 counters are put on this creature, put a +1/+1 counter on each other creature you control. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GENEROUS_PUP, "Generous Pup", "{1}{W}", &["Dog"], 2, 2)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::counters_put(
                    ObjectFilter::attached_self(),
                    CounterKind::PlusOnePlusOne,
                    Who::Any,
                ),
                vec![],
                put_counters(
                    Objects::Matching(creatures_you_control().other()),
                    CounterKind::PlusOnePlusOne,
                    1,
                ),
            )
            .with_text("Whenever one or more +1/+1 counters are put on this creature, put a +1/+1 counter on each other creature you control. This ability triggers only once each turn."),
        )
}
