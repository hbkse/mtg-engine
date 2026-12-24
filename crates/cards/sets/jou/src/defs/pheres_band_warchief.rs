use crate::ids::PHERES_BAND_WARCHIEF;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Pheres-Band Warchief: Vigilance, trample
// Other Centaur creatures you control get +1/+1 and have vigilance and trample.
pub fn card() -> CardDefinition {
    let centaurs = || {
        ObjectFilter::creature()
            .you_control()
            .subtype("Centaur")
            .other()
    };
    CardDefinition::creature(
        PHERES_BAND_WARCHIEF,
        "Pheres-Band Warchief",
        "{3}{G}",
        &["Centaur", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(Ability::anthem(centaurs(), 1, 1))
    .with_ability(Ability::grant(centaurs(), Keyword::Vigilance))
    .with_ability(Ability::grant(centaurs(), Keyword::Trample))
}
