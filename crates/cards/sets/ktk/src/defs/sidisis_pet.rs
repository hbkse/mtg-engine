use crate::ids::SIDISIS_PET;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Sidisi's Pet: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// Morph {1}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIDISIS_PET,
        "Sidisi's Pet",
        "{3}{B}",
        &["Zombie", "Ape"],
        1,
        4,
    )
    .with_keywords(&[Lifelink])
    .with_ability(Ability::morph("{1}{B}"))
}
