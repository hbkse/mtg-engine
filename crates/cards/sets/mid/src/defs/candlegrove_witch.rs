use crate::helpers::*;
use crate::ids::CANDLEGROVE_WITCH;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Candlegrove Witch: Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, this creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANDLEGROVE_WITCH,
        "Candlegrove Witch",
        "{1}{W}",
        &["Human", "Warlock"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            coven(),
            vec![],
            Effect::gain_keyword(Objects::This, Flying),
        )
        .with_text("Coven — At the beginning of combat on your turn, if you control three or more creatures with different powers, this creature gains flying until end of turn."),
    )
}
