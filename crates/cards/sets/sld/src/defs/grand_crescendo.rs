use crate::helpers::*;
use crate::ids::GRAND_CRESCENDO;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Grand Crescendo: Create X 1/1 green and white Citizen creature tokens. Creatures you control gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRAND_CRESCENDO, "Grand Crescendo", "{X}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("ncc", token_ids::CITIZEN_1_1_WHITE_GREEN),
                Amount::X,
            ),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Indestructible,
            ),
        ]),
    )
}
