use crate::helpers::*;
use crate::ids::MAZE_SKULLBOMB;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Maze Skullbomb: {1}, Sacrifice this artifact: Draw a card.
// {2}{G}, Sacrifice this artifact: Target creature you control gets +3/+3 and gains trample until end of turn. Draw a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    skullbomb(
        MAZE_SKULLBOMB,
        "Maze Skullbomb",
        "{2}{G}",
        "Target creature you control gets +3/+3 and gains trample until end of turn.",
        vec![TargetSpec::creature().you_control()],
        pump_and_grant(0, 3, 3, Keyword::Trample),
    )
}
