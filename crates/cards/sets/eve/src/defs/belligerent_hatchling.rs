use crate::ids::BELLIGERENT_HATCHLING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Belligerent Hatchling: FirstStrike
// This creature enters with four -1/-1 counters on it.
// Whenever you cast a red spell, remove a -1/-1 counter from this creature.
// Whenever you cast a white spell, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    let remove = || Effect::RemoveCounters {
        from: Objects::This,
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(1),
    };
    CardDefinition::creature(
        BELLIGERENT_HATCHLING,
        "Belligerent Hatchling",
        "{3}{R/W}",
        &["Elemental"],
        6,
        6,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Red)),
            vec![],
            remove(),
        )
        .with_text("Whenever you cast a red spell, remove a -1/-1 counter from this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::White)),
            vec![],
            remove(),
        )
        .with_text("Whenever you cast a white spell, remove a -1/-1 counter from this creature."),
    )
}
