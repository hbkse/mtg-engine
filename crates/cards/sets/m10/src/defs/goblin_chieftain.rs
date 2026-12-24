use crate::helpers::*;
use crate::ids::GOBLIN_CHIEFTAIN;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Goblin Chieftain: Haste (This creature can attack and {T} as soon as it comes under your control.)
// Other Goblin creatures you control get +1/+1 and have haste.
pub fn card() -> CardDefinition {
    let other_goblins = || creatures_you_control().subtype("Goblin").other();
    CardDefinition::creature(
        GOBLIN_CHIEFTAIN,
        "Goblin Chieftain",
        "{1}{R}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::anthem(other_goblins(), 1, 1))
    .with_ability(Ability::grant(other_goblins(), Haste))
}
