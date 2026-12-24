use crate::helpers::*;
use crate::ids::COASTAL_PIRACY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Coastal Piracy: Whenever a creature you control deals combat damage to an opponent, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COASTAL_PIRACY, "Coastal Piracy", "{2}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text(
            "Whenever a creature you control deals combat damage to an opponent, you may draw a card.",
        ),
    )
}
