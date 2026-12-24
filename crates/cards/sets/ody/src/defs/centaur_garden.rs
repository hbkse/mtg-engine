use crate::helpers::*;
use crate::ids::CENTAUR_GARDEN;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Centaur Garden: {T}: Add {G}. This land deals 1 damage to you.
// Threshold — {G}, {T}, Sacrifice this land: Target creature gets +3/+3 until end of turn. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(CENTAUR_GARDEN, "Centaur Garden")
    .with_ability(painful_mana(ManaType::Green))
    .with_ability(threshold_activated(vec![mana("{G}"), Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::creature()], Effect::pump(0, 3, 3)).with_text("Threshold — {G}, {T}, Sacrifice this land: Target creature gets +3/+3 until end of turn. Activate only if there are seven or more cards in your graveyard."))
}
