use crate::ids::WEI_STRIKE_FORCE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wei Strike Force: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEI_STRIKE_FORCE,
        "Wei Strike Force",
        "{2}{B}",
        &["Human", "Soldier"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Horsemanship])
}
