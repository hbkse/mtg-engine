use crate::helpers::*;
use crate::ids::CURIOSITY_CRAFTER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Curiosity Crafter: Flying
// You have no maximum hand size.
// Whenever a creature token you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURIOSITY_CRAFTER,
        "Curiosity Crafter",
        "{3}{U}",
        &["Bird", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                creatures_you_control().token(true),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text(
            "Whenever a creature token you control deals combat damage to a player, draw a card.",
        ),
    )
}
