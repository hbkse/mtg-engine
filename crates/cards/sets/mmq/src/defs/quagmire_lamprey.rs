use crate::ids::QUAGMIRE_LAMPREY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Quagmire Lamprey: Whenever this creature becomes blocked by a creature, put a -1/-1 counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUAGMIRE_LAMPREY,
        "Quagmire Lamprey",
        "{2}{B}",
        &["Fish"],
        1,
        1,
    )
    .with_ability(
        // Rule 509.3d.
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: None,
            },
            vec![],
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever this creature becomes blocked by a creature, put a -1/-1 counter on that creature."),
    )
}
