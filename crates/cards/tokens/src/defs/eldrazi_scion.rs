use crate::tokens::{creature, mana_ability};
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::mana::ManaType::Colorless;

/// A 1/1 colorless Eldrazi Scion creature token with "Sacrifice this
/// creature: Add {C}."
pub fn token() -> CardDefinition {
    creature("Eldrazi Scion", &[], &["Eldrazi", "Scion"], 1, 1).with_ability(mana_ability(
        vec![Cost::SacrificeThis],
        ManaProduce::Fixed(vec![Colorless]),
    ))
}
