use crate::helpers::*;
use crate::ids::APOCALYPSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Apocalypse: Exile all permanents. You discard your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(APOCALYPSE, "Apocalypse", "{2}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::permanent())),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: None,
            },
        ]),
    )
}
