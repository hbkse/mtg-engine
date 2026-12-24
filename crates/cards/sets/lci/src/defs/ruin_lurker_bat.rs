use crate::ids::RUIN_LURKER_BAT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Ruin-Lurker Bat: Flying, lifelink
// At the beginning of your end step, if you descended this turn, scry 1. (You descended if a permanent card was put into your graveyard from anywhere.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUIN_LURKER_BAT, "Ruin-Lurker Bat", "{W}", &["Bat"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::descended_this_turn(),
                vec![],
                Effect::scry(1),
            )
            .with_text("At the beginning of your end step, if you descended this turn, scry 1."),
        )
}
