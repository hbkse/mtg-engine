use crate::ids::PUT_AWAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Put Away: Counter target spell. You may shuffle up to one target card from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PUT_AWAY, "Put Away", "{2}{U}{U}").spell(
        vec![
            TargetSpec::spell(),
            TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()).optional(),
        ],
        Effect::seq(vec![
            Effect::counter(0),
            // Rule 701.24a. The shuffle is optional (the target is "up to one").
            Effect::Optional {
                effect: Box::new(Effect::PutIntoLibrary {
                    what: Objects::Target(1),
                    position: LibraryPosition::Shuffled,
                }),
            },
        ]),
    )
}
