use crate::ids::DRANNITH_MAGISTRATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Drannith Magistrate: Your opponents can't cast spells from anywhere other than their hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRANNITH_MAGISTRATE,
        "Drannith Magistrate",
        "{1}{W}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell().not_cast_from_hand(),
        casters: Who::Opponent,
    }))
}
