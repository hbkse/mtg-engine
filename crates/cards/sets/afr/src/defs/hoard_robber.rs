use crate::helpers::token;
use crate::ids::HOARD_ROBBER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Hoard Robber: Whenever this creature deals combat damage to a player, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOARD_ROBBER,
        "Hoard Robber",
        "{1}{B}",
        &["Tiefling", "Rogue"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens(token("afr", token_ids::TREASURE), 1),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, create a Treasure token.",
        ),
    )
}
