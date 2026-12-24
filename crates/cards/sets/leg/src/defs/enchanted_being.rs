use crate::ids::ENCHANTED_BEING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Enchanted Being: Prevent all combat damage that would be dealt to this creature by enchanted creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENCHANTED_BEING,
        "Enchanted Being",
        "{1}{W}{W}",
        &["Human"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: Some(true),
        to: Some(ObjectFilter::attached_self()),
        from: Some(ObjectFilter::creature().enchanted(true)),
        to_player: None,
        amount: Default::default(),
    }))
}
