use crate::ids::MISTER_FANTASTIC_REED_RICHARDS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Mister Fantastic, Reed Richards: Reach
// Whenever one or more tokens you control enter, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTER_FANTASTIC_REED_RICHARDS,
        "Mister Fantastic, Reed Richards",
        "{3}{U}",
        &["Human", "Scientist", "Hero"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent().token(true).you_control(),
            )),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever one or more tokens you control enter, you may draw a card."),
    )
}
