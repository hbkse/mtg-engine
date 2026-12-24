use crate::helpers::*;
use crate::ids::CRIMSON_CARAVANEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Crimson Caravaneer: Double strike, trample
// Whenever this creature deals combat damage to a player, create a Junk token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRIMSON_CARAVANEER, "Crimson Caravaneer", "{2}{R}", &["Human", "Scout"], 1, 2)
        .with_keywords(&[Keyword::DoubleStrike, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens(token("pip", token_ids::JUNK), 1),
            )
            .with_text("Whenever this creature deals combat damage to a player, create a Junk token. (It's an artifact with \"{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.\")"),
        )
}
