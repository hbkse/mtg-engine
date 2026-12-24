use crate::ids::DISCOMBOBULATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Discombobulate: Counter target spell. Look at the top four cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISCOMBOBULATE, "Discombobulate", "{2}{U}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(4)),
                },
                position: LibraryPosition::TopInAnyOrder,
            },
        ]),
    )
}
