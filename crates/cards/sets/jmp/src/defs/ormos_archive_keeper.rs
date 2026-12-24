use crate::helpers::*;
use crate::ids::ORMOS_ARCHIVE_KEEPER;
use mtg_engine_core::ability::{
    Ability, Cost, Instead, Keyword, ProposedEvent, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Together};

// Ormos, Archive Keeper: Flying
// If you would draw a card while your library has no cards in it, instead put five +1/+1 counters on Ormos.
// {1}{U}{U}, Discard three cards with different names: Draw five cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORMOS_ARCHIVE_KEEPER,
        "Ormos, Archive Keeper",
        "{4}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    // Rule 614.11: a replacement of a draw.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: Some(Condition::AmountEquals {
                amount: count(ObjectFilter::card_in_library().you_own()),
                n: 0,
            }),
            already_drawn: 0,
        },
        instead: Instead::Effect(Box::new(plus_one(Objects::This, 5))),
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{U}{U}"),
                Cost::DiscardCards {
                    filter: ObjectFilter::card_in_hand(),
                    count: 3,
                    together: vec![Together::DifferentNames],
                },
            ],
            vec![],
            Effect::draw(5),
        )
        .with_text("{1}{U}{U}, Discard three cards with different names: Draw five cards."),
    )
}
