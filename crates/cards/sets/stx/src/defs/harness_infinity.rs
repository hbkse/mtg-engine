use crate::ids::HARNESS_INFINITY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::FilterZone;

// Harness Infinity: Exchange your hand and graveyard.
// Exile Harness Infinity.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        HARNESS_INFINITY,
        "Harness Infinity",
        "{1}{B}{B}{B}{G}{G}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            // Rules 701.12d / 701.12f.
            Effect::exchange_zones(
                PlayerRef::Controller,
                FilterZone::Hand,
                FilterZone::Graveyard,
            ),
            Effect::exile(Objects::This),
        ]),
    )
}
