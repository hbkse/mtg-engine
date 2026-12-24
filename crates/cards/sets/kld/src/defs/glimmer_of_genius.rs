use crate::ids::GLIMMER_OF_GENIUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Glimmer of Genius: Scry 2, then draw two cards. You get {E}{E} (two energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLIMMER_OF_GENIUS, "Glimmer of Genius", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::scry(2),
            Effect::draw(2),
            Effect::energy(PlayerRef::Controller, 2),
        ]),
    )
}
