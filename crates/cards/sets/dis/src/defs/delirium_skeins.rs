use crate::ids::DELIRIUM_SKEINS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Delirium Skeins: Each player discards three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DELIRIUM_SKEINS, "Delirium Skeins", "{2}{B}").spell(
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::Discard {
                player: PlayerRef::ThatPlayer,
                count: Some(Amount::Fixed(3)),
            }),
        },
    )
}
