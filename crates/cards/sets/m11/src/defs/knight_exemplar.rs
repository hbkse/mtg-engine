use crate::helpers::*;
use crate::ids::KNIGHT_EXEMPLAR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Knight Exemplar: First strike (This creature deals combat damage before creatures without first strike.)
// Other Knight creatures you control get +1/+1 and have indestructible. (Damage and effects that say "destroy" don't destroy them.)
pub fn card() -> CardDefinition {
    let knights = || creatures_you_control().subtype("Knight").other();
    CardDefinition::creature(
        KNIGHT_EXEMPLAR,
        "Knight Exemplar",
        "{1}{W}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::anthem(knights(), 1, 1))
    .with_ability(Ability::grant(knights(), Indestructible))
}
