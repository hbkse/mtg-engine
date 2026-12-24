use crate::ids::PHOBIAN_PHANTASM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Phobian Phantasm: Flying; fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Cumulative upkeep {B} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHOBIAN_PHANTASM,
        "Phobian Phantasm",
        "{1}{B}{B}",
        &["Illusion"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Fear])
    .with_ability(Ability::cumulative_upkeep("{B}"))
}
