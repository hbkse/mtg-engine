use crate::helpers::*;
use crate::ids::THOUGHTCAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thoughtcast: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THOUGHTCAST, "Thoughtcast", "{4}{U}")
        .with_ability(Ability::Affinity(artifact()))
        .spell(vec![], Effect::draw(2))
}
