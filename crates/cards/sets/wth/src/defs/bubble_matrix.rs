use crate::ids::BUBBLE_MATRIX;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bubble Matrix: Prevent all damage that would be dealt to creatures.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BUBBLE_MATRIX, "Bubble Matrix", "{4}").with_ability(Ability::Static(
        StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::creature()),
            to_player: None,
            from: None,
            amount: Default::default(),
            then: None,
        },
    ))
}
