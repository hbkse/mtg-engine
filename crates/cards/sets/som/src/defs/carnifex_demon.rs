use crate::helpers::*;
use crate::ids::CARNIFEX_DEMON;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Carnifex Demon: Flying
// This creature enters with two -1/-1 counters on it.
// {B}, Remove a -1/-1 counter from this creature: Put a -1/-1 counter on each other creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARNIFEX_DEMON,
        "Carnifex Demon",
        "{4}{B}{B}",
        &["Phyrexian", "Demon"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::RemoveCounters {
                    counter: CounterKind::MinusOneMinusOne,
                    count: 1,
                },
            ],
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::creature().other()),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{B}, Remove a -1/-1 counter from this creature: Put a -1/-1 counter on each other creature."),
    )
}
