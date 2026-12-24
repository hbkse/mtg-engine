use crate::ids::IROASS_CHAMPION;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Iroas's Champion: Double strike (This creature deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IROASS_CHAMPION,
        "Iroas's Champion",
        "{1}{R}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::DoubleStrike])
}
