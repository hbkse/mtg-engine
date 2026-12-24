use crate::ids::TEL_JILAD_STYLUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Tel-Jilad Stylus: {T}: Put target permanent you own on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TEL_JILAD_STYLUS, "Tel-Jilad Stylus", "{1}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::permanent().you_own())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{T}: Put target permanent you own on the bottom of your library."),
    )
}
