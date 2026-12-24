use crate::ids::CLOUDCROWN_OAK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Cloudcrown Oak: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDCROWN_OAK,
        "Cloudcrown Oak",
        "{2}{G}{G}",
        &["Treefolk", "Warrior"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
}
