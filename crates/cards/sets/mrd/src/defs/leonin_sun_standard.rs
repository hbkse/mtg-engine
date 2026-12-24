use crate::helpers::*;
use crate::ids::LEONIN_SUN_STANDARD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Leonin Sun Standard: {1}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LEONIN_SUN_STANDARD, "Leonin Sun Standard", "{2}").with_ability(
        Ability::activated(vec![mana("{1}{W}")], vec![], pump_team(1, 1))
            .with_text("{1}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
