use crate::helpers::*;
use crate::ids::LOST_IN_THE_SPIRIT_WORLD;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lost in the Spirit World: Return up to one target creature to its owner's hand. Create a 1/1 colorless Spirit creature token with "This token can't block or be blocked by non-Spirit creatures."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        LOST_IN_THE_SPIRIT_WORLD,
        "Lost in the Spirit World",
        "{2}{U}",
    )
    .spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::create_tokens(
                token("tla", token_ids::SPIRIT_1_1_COLORLESS_THIS_TOKEN_CANT_BLOCK),
                1,
            ),
        ]),
    )
}
