use crate::ids::BLOODRAGE_VAMPIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Bloodrage Vampire: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODRAGE_VAMPIRE,
        "Bloodrage Vampire",
        "{2}{B}",
        &["Vampire"],
        3,
        1,
    )
    .with_ability(Ability::bloodthirst(1))
}
