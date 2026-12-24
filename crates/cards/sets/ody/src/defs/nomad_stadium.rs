use crate::helpers::*;
use crate::ids::NOMAD_STADIUM;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Nomad Stadium: {T}: Add {W}. This land deals 1 damage to you.
// Threshold — {W}, {T}, Sacrifice this land: You gain 4 life. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(NOMAD_STADIUM, "Nomad Stadium")
    .with_ability(painful_mana(ManaType::White))
    .with_ability(threshold_activated(vec![mana("{W}"), Cost::Tap, Cost::SacrificeThis], vec![], Effect::gain_life(4)).with_text("Threshold — {W}, {T}, Sacrifice this land: You gain 4 life. Activate only if there are seven or more cards in your graveyard."))
}
