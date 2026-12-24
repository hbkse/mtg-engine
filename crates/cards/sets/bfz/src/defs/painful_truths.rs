use crate::helpers::*;
use crate::ids::PAINFUL_TRUTHS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Painful Truths: Converge — You draw X cards and lose X life, where X is the number of colors of mana spent to cast this spell.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PAINFUL_TRUTHS, "Painful Truths", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: colors_spent(),
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: colors_spent(),
            },
        ]),
    )
}
