use crate::ids::HERCULES_OLYMPIAN_HERO;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Hercules, Olympian Hero: Whenever Hercules attacks, put a +1/+1 counter on him. He gains indestructible until end of turn.
// Whenever Hercules is dealt damage for the first time each turn, put that many +1/+1 counters on him. (He must survive the damage to get the counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERCULES_OLYMPIAN_HERO,
        "Hercules, Olympian Hero",
        "{3}{W}{W}",
        &["Demigod", "Warrior", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::plus_one_counters_on_self(1),
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
        ]))
        .with_text("Whenever Hercules attacks, put a +1/+1 counter on him. He gains indestructible until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            // Damage dealt at the same time is one event (603.2c), whatever dealt it.
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(ObjectFilter::attached_self())
                    .with(EventPredicate::NthAboutObject(1)),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever Hercules is dealt damage for the first time each turn, put that many +1/+1 counters on him."),
    )
}
