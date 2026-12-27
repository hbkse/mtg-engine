use crate::helpers::*;
use crate::ids::EXPEL_FROM_ORAZCA;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Expel from Orazca: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// Return target nonland permanent to its owner's hand. If you have the city's blessing, you may put that permanent on top of its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPEL_FROM_ORAZCA, "Expel from Orazca", "{1}{U}").spell(
        vec![TargetSpec::object(nonland_permanent())],
        Effect::seq(vec![
            // Rule 702.131a: ascend is the spell's first instruction.
            Effect::ascend(),
            Effect::if_else(
                Condition::citys_blessing(),
                Effect::ChoiceOf(vec![
                    Effect::ReturnToHand(Objects::Target(0))
                        .worded("Return it to its owner's hand"),
                    Effect::PutIntoLibrary {
                        what: Objects::Target(0),
                        position: LibraryPosition::Top,
                    }
                    .worded("Put it on top of its owner's library"),
                ]),
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        ]),
    )
}
