use crate::ids::TAIGAMS_SCHEMING;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Taigam's Scheming: Surveil 5. (Look at the top five cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TAIGAMS_SCHEMING, "Taigam's Scheming", "{1}{U}")
        .spell(vec![], Effect::surveil(5))
}
