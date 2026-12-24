use crate::ids::WINDREADER_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Windreader Sphinx: Flying
// Whenever a creature with flying attacks, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDREADER_SPHINX,
        "Windreader Sphinx",
        "{5}{U}{U}",
        &["Sphinx"],
        3,
        7,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 508.3a: once for each attacking creature with flying, any
        // player's.
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().with_keyword(Flying)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever a creature with flying attacks, you may draw a card."),
    )
}
