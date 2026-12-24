use crate::helpers::*;
use crate::ids::DRAGONLORD_DROMOKA;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Dragonlord Dromoka: This spell can't be countered.
// Flying, lifelink
// Your opponents can't cast spells during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONLORD_DROMOKA,
        "Dragonlord Dromoka",
        "{4}{G}{W}",
        &["Elder", "Dragon"],
        5,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
}
