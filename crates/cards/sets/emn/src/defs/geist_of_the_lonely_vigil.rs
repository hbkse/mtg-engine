use crate::helpers::*;
use crate::ids::GEIST_OF_THE_LONELY_VIGIL;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Geist of the Lonely Vigil: Defender, flying
// Delirium — This creature can attack as though it didn't have defender as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEIST_OF_THE_LONELY_VIGIL,
        "Geist of the Lonely Vigil",
        "{1}{W}",
        &["Spirit", "Cleric"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Flying])
    .with_ability(self_static(
        delirium(),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
