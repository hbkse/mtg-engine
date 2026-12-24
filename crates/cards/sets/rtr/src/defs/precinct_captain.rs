use crate::helpers::*;
use crate::ids::PRECINCT_CAPTAIN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Precinct Captain: First strike
// Whenever this creature deals combat damage to a player, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRECINCT_CAPTAIN, "Precinct Captain", "{W}{W}", &["Human", "Soldier"], 2, 2)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens(token("rtr", token_ids::SOLDIER_1_1_WHITE), 1),
            )
            .with_text("Whenever this creature deals combat damage to a player, create a 1/1 white Soldier creature token."),
        )
}
