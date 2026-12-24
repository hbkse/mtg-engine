use crate::ids::HIRED_BLADE;
use mtg_engine_core::ability::Keyword::Flash;
use mtg_engine_core::card::CardDefinition;

// Hired Blade: Flash (You may cast this spell any time you could cast an instant.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIRED_BLADE,
        "Hired Blade",
        "{2}{B}",
        &["Human", "Assassin"],
        3,
        2,
    )
    .with_keywords(&[Flash])
}
