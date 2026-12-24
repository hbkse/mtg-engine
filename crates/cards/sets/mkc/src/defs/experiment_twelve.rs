use crate::ids::EXPERIMENT_TWELVE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Experiment Twelve: Trample
// Whenever this creature or another creature you control is turned face up, put +1/+1 counters on that creature equal to its power.
// Disguise {4}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPERIMENT_TWELVE,
        "Experiment Twelve",
        "{3}{G}",
        &["Elf", "Lizard", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(
                ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::creature().you_control().other(),
                ]),
            )),
            vec![],
            // Rule 608.2h: its power as this resolves.
            Effect::PutCounters {
                on: Objects::Triggering,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever this creature or another creature you control is turned face up, put +1/+1 counters on that creature equal to its power."),
    )
    .with_ability(Ability::disguise("{4}{G}"))
}
