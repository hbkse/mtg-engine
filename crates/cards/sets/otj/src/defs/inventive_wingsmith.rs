use crate::helpers::*;
use crate::ids::INVENTIVE_WINGSMITH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Inventive Wingsmith: At the beginning of your end step, if you haven't cast a spell from your hand this turn and this creature doesn't have a flying counter on it, put a flying counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INVENTIVE_WINGSMITH,
        "Inventive Wingsmith",
        "{2}{W}",
        &["Dwarf", "Artificer"],
        2,
        4,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::All(vec![
                no_spell_from_hand_this_turn(),
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().with_counter(named("flying")),
                })),
            ]),
            vec![],
            put_counters(Objects::This, named("flying"), 1),
        )
        .with_text("At the beginning of your end step, if you haven't cast a spell from your hand this turn and this creature doesn't have a flying counter on it, put a flying counter on it."),
    )
}
