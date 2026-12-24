use crate::helpers::*;
use crate::ids::TOLARIAN_CONTEMPT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tolarian Contempt: When this enchantment enters, put a rejection counter on each creature your opponents control.
// At the beginning of your end step, for each opponent, choose up to one target creature they control with a rejection counter on it. That creature's owner puts it on their choice of the top or bottom of their library.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TOLARIAN_CONTEMPT, "Tolarian Contempt", "{3}{U}{U}")
        .with_ability(
            Ability::when_enters(put_counters(
                Objects::Matching(opponents_creatures()),
                named("rejection"),
                1,
            ))
            .with_text("When this enchantment enters, put a rejection counter on each creature your opponents control."),
        )
        // Two-player game: one opponent, so one optional target.
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .opponent_controls()
                        .with_counter(named("rejection")),
                )
                .optional()],
                // Rule 401.4: the owner chooses top or bottom.
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::OwnerChooses,
                },
            )
            .with_text("At the beginning of your end step, for each opponent, choose up to one target creature they control with a rejection counter on it. That creature's owner puts it on their choice of the top or bottom of their library."),
        )
}
