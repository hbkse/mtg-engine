use crate::ids::FARBOG_REVENANT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Farbog Revenant: Skulk (This creature can't be blocked by creatures with greater power.)
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FARBOG_REVENANT,
        "Farbog Revenant",
        "{2}{B}",
        &["Spirit"],
        1,
        3,
    )
    .with_ability(Ability::skulk())
    .with_keywords(&[Keyword::Lifelink])
}
