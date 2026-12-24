use crate::ids::VAMPIRE_CUTTHROAT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Vampire Cutthroat: Skulk (This creature can't be blocked by creatures with greater power.)
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_CUTTHROAT,
        "Vampire Cutthroat",
        "{B}",
        &["Vampire", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::skulk())
    .with_keywords(&[Keyword::Lifelink])
}
