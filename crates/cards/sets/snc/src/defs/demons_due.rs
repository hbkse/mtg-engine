use crate::helpers::*;
use crate::ids::DEMONS_DUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Demon's Due: Scry 2, then draw two cards. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEMONS_DUE, "Demon's Due", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::scry(2),
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
        ]),
    )
}
