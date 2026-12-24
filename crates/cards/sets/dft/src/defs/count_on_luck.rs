use crate::helpers::*;
use crate::ids::COUNT_ON_LUCK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Count on Luck: At the beginning of your upkeep, exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COUNT_ON_LUCK, "Count on Luck", "{R}{R}{R}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("At the beginning of your upkeep, exile the top card of your library. You may play that card this turn."),
    )
}
