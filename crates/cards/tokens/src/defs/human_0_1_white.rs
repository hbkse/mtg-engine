use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/1 white Human creature token with "Permanents can't phase in."
/// (rules 702.26a, 101.2).
pub fn token() -> CardDefinition {
    creature("Human", &[Color::White], &["Human"], 0, 1)
        .with_ability(Ability::Static(StaticAbility::PermanentsCantPhaseIn))
}
