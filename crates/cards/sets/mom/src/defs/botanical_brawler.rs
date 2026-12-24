use crate::ids::BOTANICAL_BRAWLER;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Botanical Brawler: Trample
// This creature enters with two +1/+1 counters on it.
// Whenever one or more +1/+1 counters are put on another permanent you control, if it's the first time +1/+1 counters have been put on that permanent this turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOTANICAL_BRAWLER,
        "Botanical Brawler",
        "{G}{W}",
        &["Elemental", "Warrior"],
        0,
        0,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        // Judged per permanent, counting the counters put on it before
        // this creature arrived.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::CountersPut)
                    .object(ObjectFilter::permanent().you_control().other())
                    .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne))
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever one or more +1/+1 counters are put on another permanent you control, if it's the first time +1/+1 counters have been put on that permanent this turn, put a +1/+1 counter on this creature."),
    )
}
