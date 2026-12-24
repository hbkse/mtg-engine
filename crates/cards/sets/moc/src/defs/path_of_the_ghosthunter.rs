use crate::helpers::*;
use crate::ids::PATH_OF_THE_GHOSTHUNTER;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Path of the Ghosthunter: Create X 1/1 white Spirit creature tokens with flying.
// Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos ensues.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        PATH_OF_THE_GHOSTHUNTER,
        "Path of the Ghosthunter",
        "{X}{1}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("moc", token_ids::SPIRIT_1_1_WHITE_FLYING),
                Amount::X,
            ),
            will_of_the_planeswalkers(),
        ]),
    )
}
