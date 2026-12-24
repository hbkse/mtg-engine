use crate::helpers::*;
use crate::ids::CHAINFLINGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Chainflinger: {1}{R}, {T}: This creature deals 1 damage to any target.
// Threshold — {2}{R}, {T}: This creature deals 2 damage to any target. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAINFLINGER, "Chainflinger", "{3}{R}", &["Beast"], 2, 2)
    .with_ability(Ability::activated(vec![mana("{1}{R}"), Cost::Tap], vec![TargetSpec::any_target()], Effect::damage(1, 0)).with_text("{1}{R}, {T}: This creature deals 1 damage to any target."))
    .with_ability(threshold_activated(vec![mana("{2}{R}"), Cost::Tap], vec![TargetSpec::any_target()], Effect::damage(2, 0)).with_text("Threshold — {2}{R}, {T}: This creature deals 2 damage to any target. Activate only if there are seven or more cards in your graveyard."))
}
