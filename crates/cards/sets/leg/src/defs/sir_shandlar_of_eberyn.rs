use crate::ids::SIR_SHANDLAR_OF_EBERYN;
use mtg_engine_core::card::CardDefinition;

// Sir Shandlar of Eberyn
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIR_SHANDLAR_OF_EBERYN,
        "Sir Shandlar of Eberyn",
        "{4}{G}{W}",
        &["Human", "Knight"],
        4,
        7,
    )
    .legendary()
}
