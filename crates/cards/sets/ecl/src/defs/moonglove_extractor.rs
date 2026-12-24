use crate::helpers::*;
use crate::ids::MOONGLOVE_EXTRACTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Moonglove Extractor: Whenever this creature attacks, you draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONGLOVE_EXTRACTOR,
        "Moonglove Extractor",
        "{2}{B}",
        &["Elf", "Warlock"],
        2,
        1,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ]))
        .with_text("Whenever this creature attacks, you draw a card and lose 1 life."),
    )
}
