use crate::ids::MARCHESAS_INFILTRATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Marchesa's Infiltrator: Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
// Whenever this creature deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARCHESAS_INFILTRATOR,
        "Marchesa's Infiltrator",
        "{2}{U}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::dethrone())
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature deals combat damage to a player, draw a card."),
    )
}
