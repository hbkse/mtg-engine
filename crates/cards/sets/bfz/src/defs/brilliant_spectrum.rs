use crate::helpers::*;
use crate::ids::BRILLIANT_SPECTRUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Brilliant Spectrum: Converge — Draw X cards, where X is the number of colors of mana spent to cast this spell. Then discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRILLIANT_SPECTRUM, "Brilliant Spectrum", "{3}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: colors_spent(),
            },
            discard(2),
        ]),
    )
}
