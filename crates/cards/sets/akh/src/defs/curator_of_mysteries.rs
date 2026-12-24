use crate::ids::CURATOR_OF_MYSTERIES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Curator of Mysteries: Flying
// Whenever you cycle or discard another card, scry 1.
// Cycling {U} ({U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURATOR_OF_MYSTERIES,
        "Curator of Mysteries",
        "{2}{U}{U}",
        &["Sphinx"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::discards(Who::You), vec![], Effect::scry(1))
            .with_text("Whenever you cycle or discard another card, scry 1."),
    )
    .with_ability(Ability::cycling("{U}"))
}
