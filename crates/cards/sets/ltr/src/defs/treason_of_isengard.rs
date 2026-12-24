use crate::helpers::*;
use crate::ids::TREASON_OF_ISENGARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Treason of Isengard: Put up to one target instant or sorcery card from your graveyard on top of your library.
// Amass Orcs 2. (To amass Orcs 2, put two +1/+1 counters on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TREASON_OF_ISENGARD, "Treason of Isengard", "{2}{U}").spell(
        vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard()).optional()],
        Effect::seq(vec![
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
            Effect::amass_you("Orc", 2),
        ]),
    )
}
