use crate::helpers::*;
use crate::ids::FUNERAL_RITES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Funeral Rites: You draw two cards, lose 2 life, then mill two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FUNERAL_RITES, "Funeral Rites", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        ]),
    )
}
