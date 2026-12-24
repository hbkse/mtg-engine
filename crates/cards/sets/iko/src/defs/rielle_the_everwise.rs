use crate::helpers::*;
use crate::ids::RIELLE_THE_EVERWISE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rielle, the Everwise: Rielle gets +1/+0 for each instant and sorcery card in your graveyard.
// Whenever you discard one or more cards for the first time each turn, draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIELLE_THE_EVERWISE,
        "Rielle, the Everwise",
        "{1}{U}{R}",
        &["Human", "Wizard"],
        0,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: Amount::Aggregate {
            over: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
            what: Aggregate::Count,
        },
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: the first group of discards this turn, all of it.
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any))
                    .with(EventPredicate::FirstGroupThisTurn),
            ),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever you discard one or more cards for the first time each turn, draw that many cards."),
    )
}
