use crate::ids::SHORTCUT_SEEKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shortcut Seeker: Whenever this creature deals combat damage to a player, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHORTCUT_SEEKER,
        "Shortcut Seeker",
        "{3}{U}",
        &["Human", "Rogue"],
        2,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::venture(),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, venture into the dungeon.",
        ),
    )
}
