use crate::ids::MENAGERIE_LIBERATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Menagerie Liberator: Trample
// Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MENAGERIE_LIBERATOR,
        "Menagerie Liberator",
        "{3}{G}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::melee())
}
