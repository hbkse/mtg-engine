use crate::ids::GIANT_MANTIS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Giant Mantis: Reach (This creature can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_MANTIS, "Giant Mantis", "{3}{G}", &["Insect"], 2, 4)
        .with_keywords(&[Keyword::Reach])
}
