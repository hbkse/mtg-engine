use crate::helpers::*;
use crate::ids::DIARY_OF_DREAMS;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Diary of Dreams: Whenever you cast an instant or sorcery spell, put a page counter on this artifact.
// {5}, {T}: Draw a card. This ability costs {1} less to activate for each page counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DIARY_OF_DREAMS, "Diary of Dreams", "{2}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: page(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you cast an instant or sorcery spell, put a page counter on this artifact."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                costs_less: Some(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(page()),
                }),
                ..ActivatedAbility::new(vec![mana("{5}"), Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("{5}, {T}: Draw a card. This ability costs {1} less to activate for each page counter on this artifact."),
        )
}

/// A page counter.
fn page() -> CounterKind {
    CounterKind::Named("page".to_string())
}
