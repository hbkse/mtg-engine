use crate::helpers::*;
use crate::ids::ENDURING_CURIOSITY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::Flash, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Enduring Curiosity: Flash
// Whenever a creature you control deals combat damage to a player, draw a card.
// When Enduring Curiosity dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment. (It's not a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENDURING_CURIOSITY,
        "Enduring Curiosity",
        "{2}{U}{U}",
        &["Cat", "Glimmer"],
        4,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature you control deals combat damage to a player, draw a card."),
    )
    .with_ability(enduring_return(
        "When Enduring Curiosity dies, if it was a creature, return it to the battlefield under its owner's control. It's an enchantment.",
    ))
}
