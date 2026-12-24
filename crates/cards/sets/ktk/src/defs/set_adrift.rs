use crate::helpers::*;
use crate::ids::SET_ADRIFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Set Adrift: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Put target nonland permanent on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SET_ADRIFT, "Set Adrift", "{5}{U}")
        .with_keywords(&[Keyword::Delve])
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
}
