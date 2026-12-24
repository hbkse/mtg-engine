use crate::helpers::*;
use crate::ids::LEONIN_ARMORGUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Leonin Armorguard: When this creature enters, creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_ARMORGUARD,
        "Leonin Armorguard",
        "{2}{G}{W}",
        &["Cat", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(pump_team(1, 1)).with_text(
            "When this creature enters, creatures you control get +1/+1 until end of turn.",
        ),
    )
}
