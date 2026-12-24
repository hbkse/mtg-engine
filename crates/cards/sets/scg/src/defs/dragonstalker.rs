use crate::helpers::*;
use crate::ids::DRAGONSTALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Dragonstalker: Flying, protection from Dragons
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONSTALKER,
        "Dragonstalker",
        "{4}{W}",
        &["Bird", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ProtectionFrom(any_of_type("Dragon")))
}
