use crate::ids::PROMISING_DUSKMAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Promising Duskmage: When this creature dies, if it had a +1/+1 counter on it, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROMISING_DUSKMAGE,
        "Promising Duskmage",
        "{2}{B}",
        &["Human", "Warlock"],
        2,
        3,
    )
    .with_ability(
        // Rule 603.10a: judged as it last existed.
        Ability::triggered_if(
            Trigger::this_dies(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().with_counter(CounterKind::PlusOnePlusOne),
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("When this creature dies, if it had a +1/+1 counter on it, draw a card."),
    )
}
