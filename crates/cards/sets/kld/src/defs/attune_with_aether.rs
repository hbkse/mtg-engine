use crate::helpers::*;
use crate::ids::ATTUNE_WITH_AETHER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};

// Attune with Aether: Search your library for a basic land card, reveal it, put it into your hand, then shuffle. You get {E}{E} (two energy counters).
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ATTUNE_WITH_AETHER, "Attune with Aether", "{G}").spell(
        vec![],
        Effect::seq(vec![
            search_basic_lands(1, CardDestination::Hand),
            Effect::energy(PlayerRef::Controller, 2),
        ]),
    )
}
