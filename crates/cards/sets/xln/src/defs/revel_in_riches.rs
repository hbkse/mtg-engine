use crate::helpers::*;
use crate::ids::REVEL_IN_RICHES;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Revel in Riches: Whenever a creature an opponent controls dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// At the beginning of your upkeep, if you control ten or more Treasures, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REVEL_IN_RICHES, "Revel in Riches", "{4}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(opponents_creature()),
                vec![],
                Effect::create_tokens(token("xln", token_ids::TREASURE), 1),
            )
            .with_text("Whenever a creature an opponent controls dies, create a Treasure token."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                control_at_least(ObjectFilter::permanent().subtype("Treasure").you_control(), 10),
                vec![],
                Effect::win_the_game(),
            )
            .with_text("At the beginning of your upkeep, if you control ten or more Treasures, you win the game."),
        )
}
