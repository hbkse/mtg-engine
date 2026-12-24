use crate::helpers::*;
use crate::tokens::creature;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

/// A 1/1 black Skeleton creature token with "{B}: Regenerate this creature."
pub fn token() -> CardDefinition {
    creature("Skeleton", &[Color::Black], &["Skeleton"], 1, 1).with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
