use crate::helpers::*;
use crate::ids::CURSE_OF_VITALITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Curse of Vitality: Enchant player
// Whenever enchanted player is attacked, you gain 2 life. Each opponent attacking that player does the same.
pub fn card() -> CardDefinition {
    attacked_player_curse(
        CURSE_OF_VITALITY,
        "Curse of Vitality",
        "{2}{W}",
        |player| Effect::GainLife {
            player,
            amount: Amount::Fixed(2),
        },
        "Whenever enchanted player is attacked, you gain 2 life. Each opponent attacking that player does the same.",
    )
}
