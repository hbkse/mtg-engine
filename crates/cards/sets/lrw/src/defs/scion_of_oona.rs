use crate::ids::SCION_OF_OONA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Scion of Oona: Flash
// Flying
// Other Faerie creatures you control get +1/+1.
// Other Faeries you control have shroud. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCION_OF_OONA,
        "Scion of Oona",
        "{2}{U}",
        &["Faerie", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .subtype("Faerie")
            .you_control()
            .other(),
        1,
        1,
    ))
    // Any Faerie permanent, creature or not.
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Faerie")
            .you_control()
            .other(),
        Keyword::Shroud,
    ))
}
