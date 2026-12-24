use crate::helpers::*;
use crate::ids::ARGIVIAN_PHALANX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Argivian Phalanx: Affinity for creatures (This spell costs {1} less to cast for each creature you control.)
// Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARGIVIAN_PHALANX,
        "Argivian Phalanx",
        "{5}{W}",
        &["Human", "Kor", "Soldier"],
        4,
        4,
    )
    .with_ability(Ability::Affinity(creatures_you_control()))
    .with_keywords(&[Keyword::Vigilance])
}
