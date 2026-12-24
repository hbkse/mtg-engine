use crate::helpers::{damage_each_opponent, noncreature_spell};
use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;

/// A 0/1 black Wizard creature token with "Whenever you cast a noncreature
/// spell, this token deals 1 damage to each opponent."
pub fn token() -> CardDefinition {
    creature("Wizard", &[Color::Black], &["Wizard"], 0, 1).with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            damage_each_opponent(1),
        )
        .with_text(
            "Whenever you cast a noncreature spell, this token deals 1 damage to each opponent.",
        ),
    )
}
