use crate::helpers::*;
use crate::ids::ANCIENT_CRAVING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Ancient Craving: You draw three cards and you lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANCIENT_CRAVING, "Ancient Craving", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(3), lose(3, PlayerRef::Controller)]),
    )
}
