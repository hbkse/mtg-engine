use crate::ids::MORALITY_SHIFT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Morality Shift: Exchange your graveyard and library. Then shuffle your library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORALITY_SHIFT, "Morality Shift", "{5}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exchange_zones(
                PlayerRef::Controller,
                FilterZone::Graveyard,
                FilterZone::Library,
            ),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    )
}
