use crate::helpers::*;
use crate::ids::SYLVAN_CARYATID;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Sylvan Caryatid: Defender, hexproof
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYLVAN_CARYATID,
        "Sylvan Caryatid",
        "{1}{G}",
        &["Plant"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Hexproof])
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
