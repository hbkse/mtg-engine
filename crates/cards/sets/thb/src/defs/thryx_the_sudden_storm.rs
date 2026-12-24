use crate::ids::THRYX_THE_SUDDEN_STORM;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Thryx, the Sudden Storm: Flash
// Flying
// Spells you cast with mana value 5 or greater cost {1} less to cast and can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRYX_THE_SUDDEN_STORM,
        "Thryx, the Sudden Storm",
        "{3}{U}{U}",
        &["Elemental", "Giant"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().min_mana_value(5).you_control(),
        amount: 1,
        per: None,
    }))
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().min_mana_value(5).you_control(),
    )))
}
