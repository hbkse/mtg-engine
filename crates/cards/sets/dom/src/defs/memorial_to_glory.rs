use crate::helpers::*;
use crate::ids::MEMORIAL_TO_GLORY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::White;

// Memorial to Glory: This land enters tapped.
// {T}: Add {W}.
// {3}{W}, {T}, Sacrifice this land: Create two 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::land(MEMORIAL_TO_GLORY, "Memorial to Glory")
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::add_mana(White)))
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("dom", token_ids::SOLDIER_1_1_WHITE), 2),
            )
            .with_text(
                "{3}{W}, {T}, Sacrifice this land: Create two 1/1 white Soldier creature tokens.",
            ),
        )
}
