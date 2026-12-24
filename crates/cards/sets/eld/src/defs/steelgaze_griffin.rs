use crate::ids::STEELGAZE_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Steelgaze Griffin: Flying
// Whenever you draw your second card each turn, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STEELGAZE_GRIFFIN, "Steelgaze Griffin", "{4}{U}", &["Griffin"], 2, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::draws(Who::You, Some(2)),
                vec![],
                Effect::pump_self(2, 0),
            )
            .with_text("Whenever you draw your second card each turn, this creature gets +2/+0 until end of turn."),
        )
}
