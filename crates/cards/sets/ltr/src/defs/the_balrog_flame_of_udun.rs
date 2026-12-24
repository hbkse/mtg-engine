use crate::helpers::*;
use crate::ids::THE_BALROG_FLAME_OF_UDUN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Balrog, Flame of Udûn: Trample
// When a legendary creature an opponent controls dies, put The Balrog on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_BALROG_FLAME_OF_UDUN, "The Balrog, Flame of Udûn", "{3}{B}{R}", &["Avatar", "Demon"], 7, 7)
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::dies(
                    ObjectFilter::creature()
                        .supertype(Supertype::Legendary)
                        .opponent_controls(),
                ),
                vec![],
                // Only while it's still on the battlefield (rule 400.7).
                Effect::PutIntoLibrary {
                    what: Objects::Matching(ObjectFilter::attached_self()),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("When a legendary creature an opponent controls dies, put The Balrog on the bottom of its owner's library."),
        )
}
