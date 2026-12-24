use crate::ids::CONTINGENCY_PLAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Contingency Plan: Surveil 5. (Look at the top five cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONTINGENCY_PLAN, "Contingency Plan", "{1}{U}")
        .spell(vec![], Effect::surveil(5))
}
