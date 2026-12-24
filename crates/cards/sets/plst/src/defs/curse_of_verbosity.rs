use crate::helpers::*;
use crate::ids::CURSE_OF_VERBOSITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Curse of Verbosity: Enchant player
// Whenever enchanted player is attacked, you draw a card. Each opponent attacking that player does the same.
pub fn card() -> CardDefinition {
    attacked_player_curse(
        CURSE_OF_VERBOSITY,
        "Curse of Verbosity",
        "{2}{U}",
        |player| Effect::DrawCards {
            player,
            count: Amount::Fixed(1),
        },
        "Whenever enchanted player is attacked, you draw a card. Each opponent attacking that player does the same.",
    )
}
