use crate::ids::DRASTIC_REVELATION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Drastic Revelation: Discard your hand. Draw seven cards, then discard three cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DRASTIC_REVELATION, "Drastic Revelation", "{2}{U}{B}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Fixed(7),
            },
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        ]),
    )
}
