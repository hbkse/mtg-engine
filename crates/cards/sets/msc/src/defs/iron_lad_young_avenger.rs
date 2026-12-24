use crate::helpers::*;
use crate::ids::IRON_LAD_YOUNG_AVENGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};

// Iron Lad, Young Avenger: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Noncreature spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_LAD_YOUNG_AVENGER,
        "Iron Lad, Young Avenger",
        "{2}{U/R}",
        &["Human", "Hero"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: noncreature_spell(),
        amount: 1,
        per: None,
    }))
}
