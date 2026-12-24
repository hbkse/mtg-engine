use crate::ids::LEAF_DANCER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Leaf Dancer: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEAF_DANCER, "Leaf Dancer", "{1}{G}{G}", &["Centaur"], 2, 2)
        .with_keywords(&[Keyword::Forestwalk])
}
