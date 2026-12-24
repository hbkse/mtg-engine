use crate::ids::WHEEL_OF_FORTUNE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Wheel of Fortune: Each player discards their hand, then draws seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHEEL_OF_FORTUNE, "Wheel of Fortune", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachPlayer,
                count: None,
            },
            Effect::DrawCards {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(7),
            },
        ]),
    )
}
