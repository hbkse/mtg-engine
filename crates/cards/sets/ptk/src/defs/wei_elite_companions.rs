use crate::ids::WEI_ELITE_COMPANIONS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wei Elite Companions: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEI_ELITE_COMPANIONS,
        "Wei Elite Companions",
        "{4}{B}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Horsemanship])
}
