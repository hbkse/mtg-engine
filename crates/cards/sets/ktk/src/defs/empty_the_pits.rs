use crate::helpers::*;
use crate::ids::EMPTY_THE_PITS;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Empty the Pits: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// Create X tapped 2/2 black Zombie creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EMPTY_THE_PITS, "Empty the Pits", "{X}{X}{B}{B}{B}{B}")
        .with_keywords(&[Delve])
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ktk", token_ids::ZOMBIE_2_2_BLACK),
                Amount::X,
            )
            .tokens_tapped(),
        )
}
