use crate::helpers::*;
use crate::ids::TEMUR_BANNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::ManaType;

// Temur Banner: {T}: Add {G}, {U}, or {R}.
// {G}{U}{R}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TEMUR_BANNER, "Temur Banner", "{3}")
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
            options: vec![ManaType::Green, ManaType::Blue, ManaType::Red],
            count: 1,
        })))
        .with_ability(
            Ability::activated(
                vec![mana("{G}{U}{R}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{G}{U}{R}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
