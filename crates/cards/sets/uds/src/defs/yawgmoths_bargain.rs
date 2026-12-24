use crate::ids::YAWGMOTHS_BARGAIN;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Yawgmoth's Bargain: Skip your draw step.
// Pay 1 life: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(YAWGMOTHS_BARGAIN, "Yawgmoth's Bargain", "{4}{B}{B}")
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::You,
            step: Step::Draw,
        }))
        .with_ability(
            Ability::activated(vec![Cost::PayLife(1)], vec![], Effect::draw(1))
                .with_text("Pay 1 life: Draw a card."),
        )
}
