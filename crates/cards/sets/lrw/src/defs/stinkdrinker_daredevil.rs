use crate::ids::STINKDRINKER_DAREDEVIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Stinkdrinker Daredevil: Giant spells you cast cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STINKDRINKER_DAREDEVIL,
        "Stinkdrinker Daredevil",
        "{2}{R}",
        &["Goblin", "Rogue"],
        1,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().subtype("Giant"),
        amount: 2,
        per: None,
    }))
}
