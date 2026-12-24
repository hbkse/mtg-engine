use crate::ids::SOUL_COLLECTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Soul Collector: Flying
// Whenever a creature dealt damage by this creature this turn dies, return that card to the battlefield under your control.
// Morph {B}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_COLLECTOR,
        "Soul Collector",
        "{3}{B}{B}",
        &["Vampire"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Triggering,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Whenever a creature dealt damage by this creature this turn dies, return that card to the battlefield under your control."),
    )
    .with_ability(Ability::morph("{B}{B}{B}"))
}
