use crate::ids::SECOND_GUESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Second Guess: Counter target spell that's the second spell cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SECOND_GUESS, "Second Guess", "{1}{U}").spell(
        // Rule 601.2i: the second spell any player cast this turn.
        vec![TargetSpec::object(
            ObjectFilter::spell().nth_spell_cast_this_turn(2),
        )],
        Effect::counter(0),
    )
}
