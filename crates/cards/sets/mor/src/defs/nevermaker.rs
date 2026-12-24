use crate::helpers::*;
use crate::ids::NEVERMAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Nevermaker: Flying
// When this creature leaves the battlefield, put target nonland permanent on top of its owner's library.
// Evoke {3}{U} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEVERMAKER, "Nevermaker", "{3}{U}", &["Elemental"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![mtg_engine_core::target::TargetSpec::object(
                    nonland_permanent(),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                },
            )
            .with_text("When this creature leaves the battlefield, put target nonland permanent on top of its owner's library."),
        )
        .evoke("{3}{U}")
}
