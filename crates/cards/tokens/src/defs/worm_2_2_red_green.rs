use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 2/2 red and green Worm creature token with "This token can't block."
pub fn token() -> CardDefinition {
    creature("Worm", &[Color::Red, Color::Green], &["Worm"], 2, 2).with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    ))
}
