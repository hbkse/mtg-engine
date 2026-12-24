use crate::ids::SCROLL_THIEF;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Scroll Thief: Whenever this creature deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCROLL_THIEF,
        "Scroll Thief",
        "{2}{U}",
        &["Merfolk", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card."),
    )
}
