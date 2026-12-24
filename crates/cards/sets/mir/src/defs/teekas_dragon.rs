use crate::ids::TEEKAS_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};

// Teeka's Dragon: Flying; trample; rampage 4 (Whenever this creature becomes blocked, it gets +4/+4 until end of turn for each creature blocking it beyond the first.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEEKAS_DRAGON, "Teeka's Dragon", "{9}", &["Dragon"], 5, 5)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        .with_ability(Ability::rampage(4))
}
