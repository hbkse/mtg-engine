use crate::helpers::*;
use crate::ids::SCOURGE_WOLF;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Scourge Wolf: First strike
// Delirium — This creature has double strike as long as there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCOURGE_WOLF,
        "Scourge Wolf",
        "{R}{R}",
        &["Wolf", "Horror"],
        2,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(self_static(
        delirium(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
