use crate::helpers::*;
use crate::ids::ENDLESS_RANKS_OF_THE_DEAD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Endless Ranks of the Dead: At the beginning of your upkeep, create X 2/2 black Zombie creature tokens, where X is half the number of Zombies you control, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENDLESS_RANKS_OF_THE_DEAD, "Endless Ranks of the Dead", "{2}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("isd", token_ids::ZOMBIE_2_2_BLACK)),
                    count: Amount::Half {
                        of: Box::new(count(mtg_engine_core::target::ObjectFilter::permanent().you_control().subtype("Zombie"))),
                        round_up: false,
                    },
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("At the beginning of your upkeep, create X 2/2 black Zombie creature tokens, where X is half the number of Zombies you control, rounded down."),
        )
}
