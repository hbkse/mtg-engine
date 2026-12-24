use crate::helpers::*;
use crate::ids::CADIRA_CALLER_OF_THE_SMALL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cadira, Caller of the Small: Trample
// Whenever Cadira deals combat damage to a player, for each token you control, create a 1/1 white Rabbit creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CADIRA_CALLER_OF_THE_SMALL, "Cadira, Caller of the Small", "{1}{G}{W}", &["Orc", "Ranger"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("clb", token_ids::RABBIT),
                    count(ObjectFilter::permanent().token(true).you_control()),
                ),
            )
            .with_text("Whenever Cadira deals combat damage to a player, for each token you control, create a 1/1 white Rabbit creature token."),
        )
}
