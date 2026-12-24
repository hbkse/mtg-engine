use crate::helpers::*;
use crate::ids::MOONSHADOW;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Moonshadow: Menace
// This creature enters with six -1/-1 counters on it.
// Whenever one or more permanent cards are put into your graveyard from anywhere while this creature has a -1/-1 counter on it, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOONSHADOW, "Moonshadow", "{B}", &["Elemental"], 7, 7)
        .with_keywords(&[Keyword::Menace])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(6),
            condition: None,
        }))
        .with_ability(
            // Rule 603.2: "while" is checked only as the cards are put there.
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::OneOrMore(
                        EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Any)
                            .to(FilterZone::Graveyard)
                            .object(permanent_card(FilterZone::Graveyard).you_own().token(false)),
                    )),
                    condition: Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::attached_self()
                            .with_counter(CounterKind::MinusOneMinusOne),
                    },
                },
                vec![],
                Effect::RemoveCounters {
                    from: Objects::This,
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever one or more permanent cards are put into your graveyard from anywhere while this creature has a -1/-1 counter on it, remove a -1/-1 counter from this creature."),
        )
}
