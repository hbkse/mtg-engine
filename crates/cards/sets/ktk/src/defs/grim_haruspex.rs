use crate::helpers::*;
use crate::ids::GRIM_HARUSPEX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Grim Haruspex: Morph {B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// Whenever another nontoken creature you control dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRIM_HARUSPEX,
        "Grim Haruspex",
        "{2}{B}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_ability(Ability::morph("{B}"))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other().token(false)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever another nontoken creature you control dies, draw a card."),
    )
}
