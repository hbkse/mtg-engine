use crate::ids::EXOCOMP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};

// Exocomp: Flying (This creature can't be blocked except by creatures with flying or reach.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXOCOMP, "Exocomp", "{2}{U}", &["Construct"], 3, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
}
