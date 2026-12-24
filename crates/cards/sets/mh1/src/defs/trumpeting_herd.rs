use crate::helpers::*;
use crate::ids::TRUMPETING_HERD;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Trumpeting Herd: Create a 3/3 green Elephant creature token.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRUMPETING_HERD, "Trumpeting Herd", "{2}{G}{G}")
        .spell(
            vec![],
            Effect::create_tokens(token("mh1", token_ids::ELEPHANT_3_3_GREEN), 1),
        )
        .with_keywords(&[Keyword::Rebound])
}
