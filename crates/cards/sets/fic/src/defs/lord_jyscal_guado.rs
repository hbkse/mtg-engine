use crate::ids::LORD_JYSCAL_GUADO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Lord Jyscal Guado: Flying
// At the beginning of each end step, if you put a counter on a creature this turn, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORD_JYSCAL_GUADO,
        "Lord Jyscal Guado",
        "{1}{W}",
        &["Spirit", "Cleric"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::happened_this_turn(
                EventFilter::new(EventKind::CountersPut)
                    .object(ObjectFilter::creature())
                    .by(Who::You),
            ),
            vec![],
            Effect::investigate(),
        )
        .with_text("At the beginning of each end step, if you put a counter on a creature this turn, investigate."),
    )
}
