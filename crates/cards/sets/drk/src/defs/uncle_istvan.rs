use crate::ids::UNCLE_ISTVAN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Uncle Istvan: Prevent all damage that would be dealt to this creature by creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNCLE_ISTVAN,
        "Uncle Istvan",
        "{1}{B}{B}{B}",
        &["Human"],
        1,
        3,
    )
    // Rule 615.1a: a prevention effect for damage from creature sources.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: Some(ObjectFilter::creature()),
        to_player: None,
        amount: Default::default(),
    }))
}
