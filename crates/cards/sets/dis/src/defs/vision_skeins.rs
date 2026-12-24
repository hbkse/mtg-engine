use crate::ids::VISION_SKEINS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Vision Skeins: Each player draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VISION_SKEINS, "Vision Skeins", "{1}{U}").spell(
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::DrawCards {
                player: PlayerRef::ThatPlayer,
                count: Amount::Fixed(2),
            }),
        },
    )
}
