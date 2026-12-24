use crate::ids::ISPERIA_SUPREME_JUDGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Isperia, Supreme Judge: Flying
// Whenever a creature attacks you or a planeswalker you control, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISPERIA_SUPREME_JUDGE,
        "Isperia, Supreme Judge",
        "{2}{W}{W}{U}{U}",
        &["Sphinx"],
        6,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().attacking_you_or_your_planeswalker()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text(
            "Whenever a creature attacks you or a planeswalker you control, you may draw a card.",
        ),
    )
}
