use crate::helpers::*;
use crate::ids::CHART_A_COURSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Chart a Course: Draw two cards. Then discard a card unless you attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHART_A_COURSE, "Chart a Course", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            Effect::when(
                Condition::Not(Box::new(Condition::you_attacked_this_turn())),
                discard_for(1, PlayerRef::Controller),
            ),
        ]),
    )
}
