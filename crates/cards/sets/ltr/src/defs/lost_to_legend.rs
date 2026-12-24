use crate::helpers::*;
use crate::ids::LOST_TO_LEGEND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lost to Legend: Put target nonland historic permanent into its owner's library fourth from the top. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(LOST_TO_LEGEND, "Lost to Legend", "{W}{W}").spell(
        vec![TargetSpec::object(nonland_permanent().historic())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            position: LibraryPosition::NthFromTop(4),
        },
    )
}
