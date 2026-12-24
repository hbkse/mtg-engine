use crate::helpers::*;
use crate::ids::UNEXPECTEDLY_ABSENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Unexpectedly Absent: Put target nonland permanent into its owner's library just beneath the top X cards of that library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNEXPECTEDLY_ABSENT, "Unexpectedly Absent", "{X}{W}{W}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::PutIntoLibrary {
            what: Objects::Target(0),
            // Rule 401.7: the (X+1)th from the top, or the bottom of a
            // library with fewer cards.
            position: LibraryPosition::NthFromTopAmount(Amount::Plus(Box::new(Amount::X), 1)),
        },
    )
}
