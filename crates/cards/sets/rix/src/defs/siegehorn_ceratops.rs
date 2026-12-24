use crate::ids::SIEGEHORN_CERATOPS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Siegehorn Ceratops: Enrage — Whenever this creature is dealt damage, put two +1/+1 counters on it. (It must survive the damage to get the counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIEGEHORN_CERATOPS,
        "Siegehorn Ceratops",
        "{G}{W}",
        &["Dinosaur"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(2),
            },
        )
        .with_text(
            "Enrage — Whenever this creature is dealt damage, put two +1/+1 counters on it.",
        ),
    )
}
