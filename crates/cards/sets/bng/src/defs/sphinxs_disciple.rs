use crate::ids::SPHINXS_DISCIPLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sphinx's Disciple: Flying
// Inspired — Whenever this creature becomes untapped, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINXS_DISCIPLE,
        "Sphinx's Disciple",
        "{3}{U}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Inspired — Whenever this creature becomes untapped, draw a card."),
    )
}
