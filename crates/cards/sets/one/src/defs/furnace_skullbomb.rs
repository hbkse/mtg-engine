use crate::helpers::*;
use crate::ids::FURNACE_SKULLBOMB;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Furnace Skullbomb: {1}, Sacrifice this artifact: Draw a card.
// {1}{R}, Sacrifice this artifact: Put two oil counters on target artifact or creature you control. Draw a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    skullbomb(
        FURNACE_SKULLBOMB,
        "Furnace Skullbomb",
        "{1}{R}",
        "Put two oil counters on target artifact or creature you control.",
        vec![TargetSpec::object(
            ObjectFilter::creature().with_type(Artifact).you_control(),
        )],
        put_counters(Objects::Target(0), oil(), 2),
    )
}
