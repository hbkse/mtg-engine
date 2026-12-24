use crate::ids::LURKING_CROCODILE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Lurking Crocodile: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
// Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LURKING_CROCODILE,
        "Lurking Crocodile",
        "{2}{G}",
        &["Crocodile"],
        2,
        2,
    )
    .with_keywords(&[Islandwalk])
    .with_ability(Ability::bloodthirst(1))
}
