use crate::helpers::*;
use crate::ids::BARBARIAN_RING;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Barbarian Ring: {T}: Add {R}. This land deals 1 damage to you.
// Threshold — {R}, {T}, Sacrifice this land: It deals 2 damage to any target. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(BARBARIAN_RING, "Barbarian Ring")
    .with_ability(painful_mana(ManaType::Red))
    .with_ability(threshold_activated(vec![mana("{R}"), Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::any_target()], Effect::damage(2, 0)).with_text("Threshold — {R}, {T}, Sacrifice this land: It deals 2 damage to any target. Activate only if there are seven or more cards in your graveyard."))
}
