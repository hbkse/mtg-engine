use crate::helpers::*;
use crate::ids::ANCIENT_GOLD_DRAGON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};

// Ancient Gold Dragon: Flying
// Whenever this creature deals combat damage to a player, roll a d20. You create a number of 1/1 blue Faerie Dragon creature tokens with flying equal to the result.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCIENT_GOLD_DRAGON,
        "Ancient Gold Dragon",
        "{5}{W}{W}",
        &["Elder", "Dragon"],
        7,
        10,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::roll_die(20, vec![]),
                // Rule 706.2: the result of the roll.
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("clb", token_ids::FAERIE_DRAGON),
                    Amount::SumEvents {
                        event: EventFilter::rolled_dice(Who::You),
                        window: Window::ThisResolution,
                    },
                ),
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, roll a d20. You create a number of 1/1 blue Faerie Dragon creature tokens with flying equal to the result."),
    )
}
