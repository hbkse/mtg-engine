use crate::ids::RUSHBLADE_COMMANDER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rushblade Commander: Warriors your team controls have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUSHBLADE_COMMANDER,
        "Rushblade Commander",
        "{B}{R}",
        &["Azra", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Warrior").you_control(),
        Keyword::Haste,
    ))
}
