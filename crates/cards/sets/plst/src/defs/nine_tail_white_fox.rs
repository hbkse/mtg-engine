use crate::ids::NINE_TAIL_WHITE_FOX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nine-Tail White Fox: Whenever this creature deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NINE_TAIL_WHITE_FOX,
        "Nine-Tail White Fox",
        "{2}{U}",
        &["Fox", "Spirit"],
        2,
        2,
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
