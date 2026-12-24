use crate::helpers::*;
use crate::ids::CURSE_OF_OPULENCE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Curse of Opulence: Enchant player
// Whenever enchanted player is attacked, create a Gold token. Each opponent attacking that player does the same. (A Gold token is an artifact with "Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    attacked_player_curse(
        CURSE_OF_OPULENCE,
        "Curse of Opulence",
        "{R}",
        |player| Effect::create_tokens_for(player, token("c17", token_ids::GOLD), Amount::Fixed(1)),
        "Whenever enchanted player is attacked, create a Gold token. Each opponent attacking that player does the same.",
    )
}
