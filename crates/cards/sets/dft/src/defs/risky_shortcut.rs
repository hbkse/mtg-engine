use crate::helpers::*;
use crate::ids::RISKY_SHORTCUT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Risky Shortcut: Draw two cards. Each player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RISKY_SHORTCUT, "Risky Shortcut", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::EachPlayer)]),
    )
}
