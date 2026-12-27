use crate::helpers::*;
use crate::ids::NOT_FORGOTTEN;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Not Forgotten: Put target card from a graveyard on your choice of the top or bottom of its owner's library. Create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NOT_FORGOTTEN, "Not Forgotten", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
        Effect::seq(vec![
            // "Your choice": the spell's controller picks, not the owner.
            Effect::ChoiceOf(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Top,
                }
                .worded("Top of its owner's library"),
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                }
                .worded("Bottom of its owner's library"),
            ]),
            Effect::create_tokens(token("soi", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        ]),
    )
}
