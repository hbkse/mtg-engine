use crate::helpers::*;
use crate::ids::SYMBIOTIC_DEPLOYMENT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::turn::Step;

// Symbiotic Deployment: Skip your draw step.
// {1}, Tap two untapped creatures you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SYMBIOTIC_DEPLOYMENT, "Symbiotic Deployment", "{2}{G}")
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::You,
            step: Step::Draw,
        }))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::tap_matching(creatures_you_control().tapped(false), 2),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, Tap two untapped creatures you control: Draw a card."),
        )
}
