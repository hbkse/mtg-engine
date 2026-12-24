use crate::ids::CUNNING_NIGHTBONDER;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Cunning Nightbonder: Flash
// Spells with flash you cast cost {1} less to cast and can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUNNING_NIGHTBONDER,
        "Cunning Nightbonder",
        "{U/B}{U/B}",
        &["Human", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_keyword(Keyword::Flash),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell()
            .you_control()
            .with_keyword(Keyword::Flash),
    )))
}
