use crate::ids::FIRE_NATION_AMBUSHERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Fire Nation Ambushers: Flash (You may cast this spell any time you could cast an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_NATION_AMBUSHERS,
        "Fire Nation Ambushers",
        "{2}{B}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
}
