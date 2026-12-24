use crate::ids::VAMPIRE_OUTCASTS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Vampire Outcasts: Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1 counters on it.)
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAMPIRE_OUTCASTS,
        "Vampire Outcasts",
        "{2}{B}{B}",
        &["Vampire"],
        2,
        2,
    )
    .with_keywords(&[Lifelink])
    .with_ability(Ability::bloodthirst(2))
}
