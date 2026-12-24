use crate::helpers::*;
use crate::ids::MEMORIAL_TO_GENIUS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Blue;

// Memorial to Genius: This land enters tapped.
// {T}: Add {U}.
// {4}{U}, {T}, Sacrifice this land: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::land(MEMORIAL_TO_GENIUS, "Memorial to Genius")
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::add_mana(Blue)))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{U}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(2),
            )
            .with_text("{4}{U}, {T}, Sacrifice this land: Draw two cards."),
        )
}
