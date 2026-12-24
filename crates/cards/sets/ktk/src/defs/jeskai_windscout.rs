use crate::ids::JESKAI_WINDSCOUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Jeskai Windscout: Flying
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JESKAI_WINDSCOUT,
        "Jeskai Windscout",
        "{2}{U}",
        &["Bird", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::prowess())
}
