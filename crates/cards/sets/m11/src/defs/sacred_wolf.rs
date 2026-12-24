use crate::ids::SACRED_WOLF;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Sacred Wolf: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SACRED_WOLF, "Sacred Wolf", "{2}{G}", &["Wolf"], 3, 1)
        .with_keywords(&[Keyword::Hexproof])
}
