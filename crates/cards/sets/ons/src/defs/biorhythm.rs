use crate::helpers::*;
use crate::ids::BIORHYTHM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Biorhythm: Each player's life total becomes the number of creatures they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BIORHYTHM, "Biorhythm", "{6}{G}{G}").spell(
        vec![],
        // Rule 119.5: each player gains or loses the difference.
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::SetLifeTotal {
                player: PlayerRef::ThatPlayer,
                amount: count(ObjectFilter::creature().controlled_by_that_player()),
            }),
        },
    )
}
