use crate::helpers::*;
use crate::ids::OJUTAIS_SUMMONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use crate::token_ids;

// Ojutai's Summons: Create a 2/2 blue Djinn Monk creature token with flying.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OJUTAIS_SUMMONS, "Ojutai's Summons", "{3}{U}{U}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![],
            Effect::create_tokens(token("dtk", token_ids::DJINN_MONK), 1),
        )
}
