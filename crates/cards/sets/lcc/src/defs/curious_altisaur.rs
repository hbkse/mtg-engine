use crate::ids::CURIOUS_ALTISAUR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Curious Altisaur: Reach, vigilance
// Whenever a Dinosaur you control deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CURIOUS_ALTISAUR,
        "Curious Altisaur",
        "{3}{G}",
        &["Dinosaur"],
        2,
        5,
    )
    .with_keywords(&[Reach, Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Dinosaur").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a Dinosaur you control deals combat damage to a player, draw a card."),
    )
}
