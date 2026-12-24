use crate::ids::DEFENSIVE_FORMATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Defensive Formation: Rather than the attacking player, you assign the combat damage of each creature attacking you. You can divide that creature's combat damage as you choose among any of the creatures blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEFENSIVE_FORMATION, "Defensive Formation", "{W}")
        // Rule 510.1.
        .with_ability(Ability::Static(
            StaticAbility::AssignCombatDamageOfYourAttackers,
        ))
}
