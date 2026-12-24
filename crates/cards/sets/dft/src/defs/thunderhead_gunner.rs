use crate::ids::THUNDERHEAD_GUNNER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Thunderhead Gunner: Reach
// Discard a card: Draw a card. Activate only as a sorcery and only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERHEAD_GUNNER,
        "Thunderhead Gunner",
        "{4}{R}",
        &["Shark", "Pirate"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            once_per_turn: true,
            ..ActivatedAbility::new(vec![Cost::DiscardCard], vec![], Effect::draw(1))
        })
        .with_text(
            "Discard a card: Draw a card. Activate only as a sorcery and only once each turn.",
        ),
    )
}
