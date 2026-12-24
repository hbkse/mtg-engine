use crate::helpers::*;
use crate::ids::FRACTAL_TENDER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Fractal Tender: Ward {2}
// Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this creature's power or toughness, put a +1/+1 counter on this creature.)
// At the beginning of each end step, if you put a counter on this creature this turn, create a 0/0 green and blue Fractal creature token and put three +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRACTAL_TENDER, "Fractal Tender", "{3}{G}{U}", &["Elf", "Wizard"], 3, 3)
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(Ability::increment())
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::CountersPut)
                        .object(ObjectFilter::attached_self())
                        .by(Who::You),
                ),
                vec![],
                fractal_with_counters(Amount::Fixed(3)),
            )
            .with_text("At the beginning of each end step, if you put a counter on this creature this turn, create a 0/0 green and blue Fractal creature token and put three +1/+1 counters on it."),
        )
}
