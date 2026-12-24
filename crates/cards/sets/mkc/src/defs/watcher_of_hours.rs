use crate::ids::WATCHER_OF_HOURS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Watcher of Hours: Flying, ward {3}
// Whenever you remove a time counter from this card while it's exiled, surveil 1.
// Suspend 6—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it with six time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATCHER_OF_HOURS,
        "Watcher of Hours",
        "{5}{U}",
        &["Sphinx"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(
        Ability::triggered_in_exile(
            // Rule 603.2c: once for each counter, only when you removed it.
            Trigger::EachCounter(
                EventFilter::new(EventKind::CountersRemoved)
                    .object(ObjectFilter::card_in_exile().this())
                    .with(EventPredicate::Counter(CounterKind::time()))
                    .by(Who::You),
            ),
            None,
            vec![],
            Effect::Surveil(Amount::Fixed(1)),
        )
        .with_text(
            "Whenever you remove a time counter from this card while it's exiled, surveil 1.",
        ),
    )
    .suspend(6, "{1}{U}")
}
