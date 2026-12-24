use crate::ids::KEEPER_OF_THE_LENS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

use mtg_engine_core::target::*;

// Keeper of the Lens: You may look at face-down creatures you don't control any time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_THE_LENS,
        "Keeper of the Lens",
        "{1}",
        &["Golem"],
        1,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::MayLookAt(
        ObjectFilter::creature().face_down(true).opponent_controls(),
    )))
}
