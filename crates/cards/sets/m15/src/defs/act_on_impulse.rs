use crate::helpers::*;
use crate::ids::ACT_ON_IMPULSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Act on Impulse: Exile the top three cards of your library. Until end of turn, you may play those cards. (If you cast a spell this way, you still pay its costs. You can play a land this way only if you have an available land play remaining.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ACT_ON_IMPULSE, "Act on Impulse", "{2}{R}")
        .spell(vec![], may_play_top(3, None, PlayUntil::EndOfTurn))
}
