use crate::ids::WU_LIGHT_CAVALRY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Wu Light Cavalry: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WU_LIGHT_CAVALRY,
        "Wu Light Cavalry",
        "{1}{U}",
        &["Human", "Soldier"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Horsemanship])
}
