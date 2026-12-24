use crate::ids::DANITHA_CAPASHEN_PARAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Danitha Capashen, Paragon: First strike, vigilance, lifelink
// Aura and Equipment spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DANITHA_CAPASHEN_PARAGON,
        "Danitha Capashen, Paragon",
        "{2}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[FirstStrike, Vigilance, Lifelink])
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Aura").subtype("Equipment"),
        amount: 1,
        per: None,
    }))
}
