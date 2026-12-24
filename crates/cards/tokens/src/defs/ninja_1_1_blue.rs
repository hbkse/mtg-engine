use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 1/1 blue Ninja creature token with "This creature can't be blocked."
pub fn token() -> CardDefinition {
    creature("Ninja", &[Color::Blue], &["Ninja"], 1, 1).with_ability(Ability::Static(
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
}
