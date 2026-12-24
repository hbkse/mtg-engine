use crate::ids::TITHE_DRINKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Tithe Drinker: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TITHE_DRINKER, "Tithe Drinker", "{W}{B}", &["Vampire"], 2, 1)
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(Ability::extort())
}
