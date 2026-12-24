use crate::helpers::*;
use crate::ids::PHYREXIAN_GARGANTUA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Phyrexian Gargantua: When this creature enters, you draw two cards and you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_GARGANTUA,
        "Phyrexian Gargantua",
        "{4}{B}{B}",
        &["Phyrexian", "Horror"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
        ]))
        .with_text("When this creature enters, you draw two cards and you lose 2 life."),
    )
}
