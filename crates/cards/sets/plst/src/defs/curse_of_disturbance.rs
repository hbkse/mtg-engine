use crate::helpers::*;
use crate::ids::CURSE_OF_DISTURBANCE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Curse of Disturbance: Enchant player
// Whenever enchanted player is attacked, create a 2/2 black Zombie creature token. Each opponent attacking that player does the same.
pub fn card() -> CardDefinition {
    attacked_player_curse(
        CURSE_OF_DISTURBANCE,
        "Curse of Disturbance",
        "{2}{B}",
        |player| {
            Effect::create_tokens_for(
                player,
                token("c17", token_ids::ZOMBIE_2_2_BLACK),
                Amount::Fixed(1),
            )
        },
        "Whenever enchanted player is attacked, create a 2/2 black Zombie creature token. Each opponent attacking that player does the same.",
    )
}
