use crate::helpers::*;
use crate::ids::NOMADS_ASSEMBLY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Nomads' Assembly: Create a 1/1 white Kor Soldier creature token for each creature you control.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NOMADS_ASSEMBLY, "Nomads' Assembly", "{4}{W}{W}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("zen", token_ids::KOR_SOLDIER),
                count(creatures_you_control()),
            ),
        )
}
