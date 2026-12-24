use crate::ids::SHADOWMAGE_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shadowmage Infiltrator: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Whenever this creature deals combat damage to a player, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHADOWMAGE_INFILTRATOR,
        "Shadowmage Infiltrator",
        "{1}{U}{B}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may draw a card."),
    )
}
