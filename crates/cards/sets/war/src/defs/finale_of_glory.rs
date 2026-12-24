use crate::helpers::*;
use crate::ids::FINALE_OF_GLORY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Finale of Glory: Create X 2/2 white Soldier creature tokens with vigilance. If X is 10 or more, also create X 4/4 white Angel creature tokens with flying and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINALE_OF_GLORY, "Finale of Glory", "{X}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("war", token_ids::SOLDIER_2_2_WHITE_VIGILANCE),
                Amount::X,
            ),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::X,
                    n: 10,
                },
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("war", token_ids::ANGEL_4_4_WHITE_FLYING_VIGILANCE),
                    Amount::X,
                ),
            ),
        ]),
    )
}
