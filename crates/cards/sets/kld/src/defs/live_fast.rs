use crate::helpers::*;
use crate::ids::LIVE_FAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Live Fast: You draw two cards, lose 2 life, and get {E}{E} (two energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LIVE_FAST, "Live Fast", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
            Effect::energy(PlayerRef::Controller, 2),
        ]),
    )
}
