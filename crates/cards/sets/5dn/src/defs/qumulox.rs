use crate::helpers::*;
use crate::ids::QUMULOX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Qumulox: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUMULOX, "Qumulox", "{6}{U}{U}", &["Beast"], 5, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::Affinity(artifact()))
}
