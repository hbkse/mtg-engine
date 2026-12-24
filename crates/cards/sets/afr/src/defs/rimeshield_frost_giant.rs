use crate::ids::RIMESHIELD_FROST_GIANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Rimeshield Frost Giant: Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIMESHIELD_FROST_GIANT,
        "Rimeshield Frost Giant",
        "{3}{U}{U}",
        &["Giant", "Warrior"],
        4,
        5,
    )
    .with_ability(Ability::ward("{3}", 0))
}
