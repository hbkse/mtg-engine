use crate::ids::THISTLEDOWN_LIEGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Thistledown Liege: Flash
// Other white creatures you control get +1/+1.
// Other blue creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THISTLEDOWN_LIEGE,
        "Thistledown Liege",
        "{1}{W/U}{W/U}{W/U}",
        &["Kithkin", "Knight"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    // Two separate, cumulative anthems.
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .you_control()
            .other()
            .color(Color::White),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .you_control()
            .other()
            .color(Color::Blue),
        1,
        1,
    ))
}
