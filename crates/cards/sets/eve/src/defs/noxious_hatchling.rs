use crate::ids::NOXIOUS_HATCHLING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Noxious Hatchling: This creature enters with four -1/-1 counters on it.
// Wither (This deals damage to creatures in the form of -1/-1 counters.)
// Whenever you cast a black spell, remove a -1/-1 counter from this creature.
// Whenever you cast a green spell, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    let remove_counter = |color: Color| {
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(color)),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::creature(
        NOXIOUS_HATCHLING,
        "Noxious Hatchling",
        "{3}{B/G}",
        &["Elemental"],
        6,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_keywords(&[Keyword::Wither])
    .with_ability(
        remove_counter(Color::Black).with_text(
            "Whenever you cast a black spell, remove a -1/-1 counter from this creature.",
        ),
    )
    .with_ability(
        remove_counter(Color::Green).with_text(
            "Whenever you cast a green spell, remove a -1/-1 counter from this creature.",
        ),
    )
}
