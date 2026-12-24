use crate::helpers::*;
use crate::ids::DESCEND_UPON_THE_SINFUL;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Descend upon the Sinful: Exile all creatures.
// Delirium — Create a 4/4 white Angel creature token with flying if there are four or more card types among cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        DESCEND_UPON_THE_SINFUL,
        "Descend upon the Sinful",
        "{4}{W}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::creature())),
            Effect::when(
                delirium(),
                Effect::create_tokens(token("soi", token_ids::ANGEL_4_4_WHITE_FLYING), 1),
            ),
        ]),
    )
}
