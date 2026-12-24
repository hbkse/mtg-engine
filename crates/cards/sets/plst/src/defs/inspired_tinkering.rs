use crate::helpers::*;
use crate::ids::INSPIRED_TINKERING;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Inspired Tinkering: Exile the top three cards of your library. Until the end of your next turn, you may play those cards.
// Create three Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSPIRED_TINKERING, "Inspired Tinkering", "{4}{R}").spell(
        vec![],
        Effect::seq(vec![
            may_play_top(3, None, PlayUntil::EndOfYourNextTurn),
            Effect::create_tokens(token("clb", token_ids::TREASURE), 3),
        ]),
    )
}
