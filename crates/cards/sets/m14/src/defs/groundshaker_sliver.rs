use crate::ids::GROUNDSHAKER_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Groundshaker Sliver: Sliver creatures you control have trample. (A creature with trample can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GROUNDSHAKER_SLIVER,
        "Groundshaker Sliver",
        "{6}{G}",
        &["Sliver"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().subtype("Sliver").you_control(),
        ability: Box::new(Ability::Keyword(Trample)),
    }))
}
