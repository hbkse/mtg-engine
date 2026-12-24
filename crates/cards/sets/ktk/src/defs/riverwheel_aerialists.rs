use crate::ids::RIVERWHEEL_AERIALISTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Riverwheel Aerialists: Flying
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIVERWHEEL_AERIALISTS,
        "Riverwheel Aerialists",
        "{5}{U}",
        &["Djinn", "Monk"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::prowess())
}
