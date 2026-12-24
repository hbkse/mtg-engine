use crate::helpers::*;
use crate::ids::AMBITIONS_COST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Ambition's Cost: You draw three cards and lose 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AMBITIONS_COST, "Ambition's Cost", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(3), lose(3, PlayerRef::Controller)]),
    )
}
