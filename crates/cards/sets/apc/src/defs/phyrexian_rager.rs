use crate::helpers::*;
use crate::ids::PHYREXIAN_RAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Phyrexian Rager: When this creature enters, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_RAGER,
        "Phyrexian Rager",
        "{2}{B}",
        &["Phyrexian", "Horror"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, you draw a card and you lose 1 life."),
    )
}
