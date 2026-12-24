use crate::ids::SAPRAZZAN_OUTRIGGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Saprazzan Outrigger: When this creature attacks or blocks, put it on top of its owner's library at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAPRAZZAN_OUTRIGGER, "Saprazzan Outrigger", "{3}{U}", &["Merfolk"], 5, 5)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_attacks(),
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: false,
                        blocked: None,
                    },
                ]),
                vec![],
                // Rule 511.2: at the beginning of the end of combat step.
                Effect::delayed(
                    DelayedAt::EndOfCombat,
                    Effect::PutIntoLibrary {
                        what: Objects::This,
                        position: LibraryPosition::Top,
                    },
                ),
            )
            .with_text("When this creature attacks or blocks, put it on top of its owner's library at end of combat."),
        )
}
