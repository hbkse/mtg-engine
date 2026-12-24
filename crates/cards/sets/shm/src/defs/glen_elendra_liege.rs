use crate::ids::GLEN_ELENDRA_LIEGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Glen Elendra Liege: Flying
// Other blue creatures you control get +1/+1.
// Other black creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLEN_ELENDRA_LIEGE,
        "Glen Elendra Liege",
        "{1}{U/B}{U/B}{U/B}",
        &["Faerie", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Two separate, cumulative anthems.
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .you_control()
            .other()
            .color(Color::Blue),
        1,
        1,
    ))
    .with_ability(Ability::anthem(
        ObjectFilter::creature()
            .you_control()
            .other()
            .color(Color::Black),
        1,
        1,
    ))
}
