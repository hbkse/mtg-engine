use crate::helpers::*;
use crate::ids::QUANTUM_RIDDLER;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Quantum Riddler: Flying
// When this creature enters, draw a card.
// As long as you have one or fewer cards in hand, if you would draw one or more cards, you draw that many cards plus one instead.
// Warp {1}{U}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUANTUM_RIDDLER,
        "Quantum Riddler",
        "{3}{U}{U}",
        &["Sphinx"],
        4,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
    // Rule 614.1a.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_hand().you_control()),
            n: 2,
        })),
        StaticAbility::Replace {
            event: ProposedEvent::DrawsSeveral {
                who: Who::You,
                at_least: 1,
            },
            instead: Instead::Plus(Amount::Fixed(1)),
        },
    ))
    .with_ability(Ability::warp("{1}{U}"))
}
