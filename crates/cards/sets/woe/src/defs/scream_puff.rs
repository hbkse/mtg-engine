use crate::helpers::*;
use crate::ids::SCREAM_PUFF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Scream Puff: Deathtouch
// Whenever this creature deals combat damage to a player, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCREAM_PUFF, "Scream Puff", "{4}{B}", &["Horror"], 4, 5)
        .with_keywords(&[Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens(token("woe", token_ids::FOOD), 1),
            )
            .with_text(
                "Whenever this creature deals combat damage to a player, create a Food token.",
            ),
        )
}
