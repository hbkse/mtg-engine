use crate::helpers::*;
use crate::ids::ESCAPE_TO_THE_WILDS;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};

// Escape to the Wilds: Exile the top five cards of your library. You may play cards exiled this way until the end of your next turn.
// You may play an additional land this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ESCAPE_TO_THE_WILDS, "Escape to the Wilds", "{3}{R}{G}").spell(
        vec![],
        Effect::seq(vec![
            may_play_top(5, None, PlayUntil::EndOfYourNextTurn),
            Effect::this_turn_only(StaticAbility::AdditionalLand),
        ]),
    )
}
