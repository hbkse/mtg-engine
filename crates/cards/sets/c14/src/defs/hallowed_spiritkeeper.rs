use crate::helpers::*;
use crate::ids::HALLOWED_SPIRITKEEPER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hallowed Spiritkeeper: Vigilance
// When this creature dies, create X 1/1 white Spirit creature tokens with flying, where X is the number of creature cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HALLOWED_SPIRITKEEPER, "Hallowed Spiritkeeper", "{1}{W}{W}", &["Avatar"], 3, 2)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_dies(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("c14", token_ids::SPIRIT_1_1_WHITE_FLYING),
            count(creature_card_in_your_graveyard()),
        ))
        .with_text("When this creature dies, create X 1/1 white Spirit creature tokens with flying, where X is the number of creature cards in your graveyard."),
    )
}
