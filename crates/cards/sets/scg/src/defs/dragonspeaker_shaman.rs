use crate::ids::DRAGONSPEAKER_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Dragonspeaker Shaman: Dragon spells you cast cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONSPEAKER_SHAMAN,
        "Dragonspeaker Shaman",
        "{1}{R}{R}",
        &["Human", "Barbarian", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Dragon"),
        amount: 2,
        per: None,
    }))
}
