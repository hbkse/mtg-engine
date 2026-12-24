use crate::helpers::*;
use crate::ids::SCOURGE_OF_SKOLA_VALE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Scourge of Skola Vale: Trample
// This creature enters with two +1/+1 counters on it.
// {T}, Sacrifice another creature: Put a number of +1/+1 counters on this creature equal to the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOURGE_OF_SKOLA_VALE,
        "Scourge of Skola Vale",
        "{2}{G}",
        &["Hydra"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                // Rule 608.2h: the sacrificed creature's toughness as it last existed.
                count: Amount::Quantity {
                    of: Objects::PaidForCost,
                    what: Quantity::Toughness,
                },
            },
        )
        .with_text("{T}, Sacrifice another creature: Put a number of +1/+1 counters on this creature equal to the sacrificed creature's toughness."),
    )
}
