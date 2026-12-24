use crate::helpers::*;
use crate::ids::AIR_NOMAD_STUDENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Air Nomad Student: Flying
// At the beginning of your end step, if this creature didn't attack this turn, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AIR_NOMAD_STUDENT,
        "Air Nomad Student",
        "{3}{W}",
        &["Human", "Monk"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self().attacked_this_turn(),
            })),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("At the beginning of your end step, if this creature didn't attack this turn, put a +1/+1 counter on it."),
    )
}
