use crate::helpers::token;
use crate::ids::DRIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Drider: Reach
// Whenever this creature deals combat damage to a player, create a 2/1 black Spider creature token with reach and menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DRIDER, "Drider", "{4}{B}", &["Elf", "Spider"], 4, 3)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens(token("afr", token_ids::SPIDER_2_1_BLACK), 1),
            )
            .with_text("Whenever this creature deals combat damage to a player, create a 2/1 black Spider creature token with reach and menace."),
        )
}
