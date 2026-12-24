use crate::helpers::*;
use crate::ids::BLOSSOM_BLESSED_ANGEL_SEED_SUTURE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Blossom-Blessed Angel: Flying, vigilance. This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Seed Suture: Put a +1/+1 counter on target creature. You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOSSOM_BLESSED_ANGEL_SEED_SUTURE,
        "Blossom-Blessed Angel",
        "{3}{W}",
        &["Angel", "Cleric"],
        2,
        4,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(seed_suture(BLOSSOM_BLESSED_ANGEL_SEED_SUTURE))
}
