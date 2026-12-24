use crate::ids::BILIOUS_SKULLDWELLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Bilious Skulldweller: Deathtouch
// Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BILIOUS_SKULLDWELLER,
        "Bilious Skulldweller",
        "{B}",
        &["Phyrexian", "Insect"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::toxic(1))
}
