use crate::helpers::*;
use crate::ids::JESKAI_BANNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::ManaType;

// Jeskai Banner: {T}: Add {U}, {R}, or {W}.
// {U}{R}{W}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JESKAI_BANNER, "Jeskai Banner", "{3}")
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
            options: vec![ManaType::Blue, ManaType::Red, ManaType::White],
            count: 1,
        })))
        .with_ability(
            Ability::activated(
                vec![mana("{U}{R}{W}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{U}{R}{W}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
