use crate::helpers::*;
use crate::ids::PRIME_SPEAKER_ZEGANA;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Prime Speaker Zegana: Prime Speaker Zegana enters with X +1/+1 counters on it, where X is the greatest power among other creatures you control. When Prime Speaker Zegana enters, draw cards equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIME_SPEAKER_ZEGANA,
        "Prime Speaker Zegana",
        "{2}{G}{G}{U}{U}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            over: Objects::Matching(creatures_you_control().other()),
            what: Aggregate::GreatestPower,
        },
        condition: None,
    }))
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        })
        .with_text("When Prime Speaker Zegana enters, draw cards equal to its power."),
    )
}
