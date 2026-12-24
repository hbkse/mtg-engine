use crate::helpers::*;
use crate::ids::CRUEL_TRUTHS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Cruel Truths: Surveil 2, then draw two cards. You lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUEL_TRUTHS, "Cruel Truths", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::surveil(2),
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
        ]),
    )
}
