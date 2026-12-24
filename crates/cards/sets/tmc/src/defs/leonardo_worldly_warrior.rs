use crate::helpers::*;
use crate::ids::LEONARDO_WORLDLY_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Leonardo, Worldly Warrior: Affinity for creatures (This spell costs {1} less to cast for each creature you control.)
// Double strike (This creature deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONARDO_WORLDLY_WARRIOR,
        "Leonardo, Worldly Warrior",
        "{7}{W}",
        &["Mutant", "Ninja", "Turtle"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Affinity(creatures_you_control()))
    .with_keywords(&[Keyword::DoubleStrike])
}
