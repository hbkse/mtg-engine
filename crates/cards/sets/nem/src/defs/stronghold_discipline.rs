use crate::helpers::*;
use crate::ids::STRONGHOLD_DISCIPLINE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Stronghold Discipline: Each player loses 1 life for each creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRONGHOLD_DISCIPLINE, "Stronghold Discipline", "{2}{B}{B}").spell(
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachPlayer,
            effect: Box::new(Effect::LoseLife {
                player: PlayerRef::ThatPlayer,
                amount: count(ObjectFilter::creature().controlled_by_that_player()),
            }),
        },
    )
}
