use crate::ids::ANCIENT_SILVER_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Ancient Silver Dragon: Flying
// Whenever this creature deals combat damage to a player, roll a d20. Draw cards equal to the result. You have no maximum hand size for the rest of the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_SILVER_DRAGON, "Ancient Silver Dragon", "{6}{U}{U}", &["Elder", "Dragon"], 8, 8)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    // Rule 706.4: no results table.
                    Effect::roll_die(20, vec![]).named("result"),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::named("result"),
                    },
                    Effect::no_maximum_hand_size_for_the_rest_of_the_game(),
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, roll a d20. Draw cards equal to the result. You have no maximum hand size for the rest of the game."),
        )
}
