use crate::ids::LENS_OF_CLARITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

use mtg_engine_core::target::*;

// Lens of Clarity: You may look at the top card of your library and at face-down creatures you don't control any time.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LENS_OF_CLARITY, "Lens of Clarity", "{1}")
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::MayLookAt(
            ObjectFilter::creature().face_down(true).opponent_controls(),
        )))
}
