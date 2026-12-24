use crate::helpers::*;
use crate::ids::WHITE_SUNS_ZENITH;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// White Sun's Zenith: Create X 2/2 white Cat creature tokens. Shuffle White Sun's Zenith into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WHITE_SUNS_ZENITH, "White Sun's Zenith", "{X}{W}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("mbs", token_ids::CAT_2_2_WHITE),
                Amount::X,
            ),
            // Rule 608.2n: the resolving spell is shuffled into its owner's
            // library instead of going to the graveyard.
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
