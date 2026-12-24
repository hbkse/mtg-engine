use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 1/1 white Tribble creature token with "This token can't block."
pub fn token() -> CardDefinition {
    creature("Tribble", &[Color::White], &["Tribble"], 1, 1).with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    ))
}
