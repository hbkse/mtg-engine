use crate::helpers::*;
use crate::ids::AMBITIOUS_DRAGONBORN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ambitious Dragonborn: This creature enters with X +1/+1 counters on it, where X is the greatest power among creatures you control and creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMBITIOUS_DRAGONBORN,
        "Ambitious Dragonborn",
        "{3}{G}",
        &["Dragon", "Barbarian"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                creatures_you_control(),
                creature_card_in_your_graveyard(),
            ])),
            what: Aggregate::GreatestPower,
        },
        condition: None,
    }))
}
