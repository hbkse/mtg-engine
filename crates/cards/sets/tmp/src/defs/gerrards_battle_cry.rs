use crate::helpers::*;
use crate::ids::GERRARDS_BATTLE_CRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Gerrard's Battle Cry: {2}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GERRARDS_BATTLE_CRY, "Gerrard's Battle Cry", "{W}").with_ability(
        Ability::activated(vec![mana("{2}{W}")], vec![], pump_team(1, 1))
            .with_text("{2}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
