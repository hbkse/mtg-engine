use crate::ids::FIRE_NATION_SOLDIER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Fire Nation Soldier: Haste (This creature can attack and {T} as soon as it comes under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_NATION_SOLDIER,
        "Fire Nation Soldier",
        "{2}{R}",
        &["Human", "Soldier"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Haste])
}
