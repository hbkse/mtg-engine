use crate::helpers::*;
use crate::ids::ABZAN_BANNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::ManaType;

// Abzan Banner: {T}: Add {W}, {B}, or {G}.
// {W}{B}{G}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ABZAN_BANNER, "Abzan Banner", "{3}")
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
            options: vec![ManaType::White, ManaType::Black, ManaType::Green],
            count: 1,
        })))
        .with_ability(
            Ability::activated(
                vec![mana("{W}{B}{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{W}{B}{G}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
