use crate::helpers::*;
use crate::ids::MARDU_BANNER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::mana::ManaType;

// Mardu Banner: {T}: Add {R}, {W}, or {B}.
// {R}{W}{B}, {T}, Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MARDU_BANNER, "Mardu Banner", "{3}")
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
            options: vec![ManaType::Red, ManaType::White, ManaType::Black],
            count: 1,
        })))
        .with_ability(
            Ability::activated(
                vec![mana("{R}{W}{B}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{R}{W}{B}, {T}, Sacrifice this artifact: Draw a card."),
        )
}
