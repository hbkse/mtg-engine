use crate::ids::SOUND_THE_TRUMPETS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sound the Trumpets: Counter target spell. If that spell's mana value was 2 or less, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
pub fn card() -> CardDefinition {
    let counter = || Effect::counter(0);
    CardDefinition::instant(SOUND_THE_TRUMPETS, "Sound the Trumpets", "{1}{U}{U}").spell(
        vec![TargetSpec::spell()],
        // "That spell's mana value" is the spell's, judged on the stack
        // (rule 202.3e: an X counts there, not in the graveyard).
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::spell().max_mana_value(2),
            },
            Effect::seq(vec![counter(), Effect::recruit()]),
            counter(),
        ),
    )
}
