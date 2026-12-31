use crate::helpers::*;
use crate::ids::THE_MASTERS_OF_EVIL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// The Masters of Evil: Other Villains you control get +2/+1.
// {1}{B}, Discard this card: Search your library for a Plan card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_MASTERS_OF_EVIL,
        "The Masters of Evil",
        "{5}{B}",
        &["Human", "Villain"],
        5,
        6,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Villain")
            .you_control()
            .other(),
        2,
        1,
    ))
    .with_ability(
        // Rule 113.6j: "discard this card" works only from the hand.
        Ability::activated(
            vec![mana("{1}{B}"), Cost::DiscardThis],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().subtype("Plan"),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text("{1}{B}, Discard this card: Search your library for a Plan card, reveal it, put it into your hand, then shuffle."),
    )
}
