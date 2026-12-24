use crate::helpers::*;
use crate::ids::RISKY_RESEARCH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Risky Research: Surveil 2, then draw two cards. You lose 2 life. (To surveil 2, look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISKY_RESEARCH, "Risky Research", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::surveil(2),
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
        ]),
    )
}
