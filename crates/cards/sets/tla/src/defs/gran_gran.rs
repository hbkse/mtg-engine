use crate::helpers::*;
use crate::ids::GRAN_GRAN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Gran-Gran: Whenever Gran-Gran becomes tapped, draw a card, then discard a card.
// Noncreature spells you cast cost {1} less to cast as long as there are three or more Lesson cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAN_GRAN,
        "Gran-Gran",
        "{U}",
        &["Human", "Peasant", "Ally"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            loot(),
        )
        .with_text("Whenever Gran-Gran becomes tapped, draw a card, then discard a card."),
    )
    .with_ability(Ability::as_long_as(
        lessons(3),
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell().not_type(Creature),
            amount: 1,
            per: None,
        },
    ))
}
