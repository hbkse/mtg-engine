use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// Vanishing 3 and "Prevent all damage that would be dealt to this creature."
pub fn token() -> CardDefinition {
    creature("Human Noble", &[Color::White], &["Human", "Noble"], 1, 1)
        .vanishing(Some(3))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: None,
            amount: Default::default(),
            then: None,
        }))
}
