use crate::helpers::*;
use crate::ids::MARCH_OF_THE_MULTITUDES;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Convoke;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// March of the Multitudes: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Create X 1/1 white Soldier creature tokens with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        MARCH_OF_THE_MULTITUDES,
        "March of the Multitudes",
        "{X}{G}{W}{W}",
    )
    .with_keywords(&[Convoke])
    .spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("grn", token_ids::SOLDIER_1_1_WHITE_LIFELINK),
            Amount::X,
        ),
    )
}
