use crate::ids::MENTAL_NOTE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Mental Note: Mill two cards.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MENTAL_NOTE, "Mental Note", "{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
            Effect::draw(1),
        ]),
    )
}
