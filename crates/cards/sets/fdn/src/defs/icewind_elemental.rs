use crate::helpers::*;
use crate::ids::ICEWIND_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Icewind Elemental: Flying. When this creature enters, draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ICEWIND_ELEMENTAL,
        "Icewind Elemental",
        "{4}{U}",
        &["Elemental"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            discard_for(1, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, draw a card, then discard a card."),
    )
}
