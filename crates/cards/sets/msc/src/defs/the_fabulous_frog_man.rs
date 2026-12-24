use crate::ids::THE_FABULOUS_FROG_MAN;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// The Fabulous Frog-Man: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FABULOUS_FROG_MAN,
        "The Fabulous Frog-Man",
        "{2}{G}",
        &["Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach])
}
