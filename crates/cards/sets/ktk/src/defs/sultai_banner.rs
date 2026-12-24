use crate::helpers::*;
use crate::ids::SULTAI_BANNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::ManaType;

// Sultai Banner: {T}: Add {B}, {G}, or {U}.
// {B}{G}{U}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SULTAI_BANNER, "Sultai Banner", "{3}")
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
            options: vec![ManaType::Black, ManaType::Green, ManaType::Blue],
            count: 1,
        })))
        .with_ability(
            Ability::activated(
                vec![mana("{B}{G}{U}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{B}{G}{U}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
