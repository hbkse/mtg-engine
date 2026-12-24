use crate::helpers::*;
use crate::ids::CABAL_PIT;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Cabal Pit: {T}: Add {B}. This land deals 1 damage to you.
// Threshold — {B}, {T}, Sacrifice this land: Target creature gets -2/-2 until end of turn. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(CABAL_PIT, "Cabal Pit")
    .with_ability(painful_mana(ManaType::Black))
    .with_ability(threshold_activated(vec![mana("{B}"), Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::creature()], Effect::pump(0, -2, -2)).with_text("Threshold — {B}, {T}, Sacrifice this land: Target creature gets -2/-2 until end of turn. Activate only if there are seven or more cards in your graveyard."))
}
