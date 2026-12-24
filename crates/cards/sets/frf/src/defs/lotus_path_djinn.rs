use crate::ids::LOTUS_PATH_DJINN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Lotus Path Djinn: Flying
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOTUS_PATH_DJINN,
        "Lotus Path Djinn",
        "{3}{U}",
        &["Djinn", "Monk"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::prowess())
}
