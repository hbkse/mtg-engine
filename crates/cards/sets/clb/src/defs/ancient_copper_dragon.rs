use crate::helpers::*;
use crate::ids::ANCIENT_COPPER_DRAGON;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Ancient Copper Dragon: Flying
// Whenever this creature deals combat damage to a player, roll a d20. You create a number of Treasure tokens equal to the result.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANCIENT_COPPER_DRAGON, "Ancient Copper Dragon", "{4}{R}{R}", &["Elder", "Dragon"], 6, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::seq(vec![
                    Effect::roll_die(20, vec![]),
                    // Rule 706.4: the result of the one roll this makes.
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("clb", token_ids::TREASURE),
                        Amount::SumEvents {
                            event: EventFilter::rolled_dice(Who::You),
                            window: Window::ThisResolution,
                        },
                    ),
                ]),
            )
            .with_text("Whenever this creature deals combat damage to a player, roll a d20. You create a number of Treasure tokens equal to the result."),
        )
}
