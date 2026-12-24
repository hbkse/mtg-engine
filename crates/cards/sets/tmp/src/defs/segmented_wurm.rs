use crate::helpers::*;
use crate::ids::SEGMENTED_WURM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Segmented Wurm: Whenever this creature becomes the target of a spell or ability, put a -1/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEGMENTED_WURM,
        "Segmented Wurm",
        "{3}{R}{G}",
        &["Wurm"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Any),
            vec![],
            put_counters(Objects::This, CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("Whenever this creature becomes the target of a spell or ability, put a -1/-1 counter on it."),
    )
}
