use crate::ids::VORACIOUS_HATCHLING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Voracious Hatchling: Lifelink
// This creature enters with four -1/-1 counters on it.
// Whenever you cast a white spell, remove a -1/-1 counter from this creature.
// Whenever you cast a black spell, remove a -1/-1 counter from this creature.
pub fn card() -> CardDefinition {
    let remove = || Effect::RemoveCounters {
        from: Objects::This,
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(1),
    };
    CardDefinition::creature(
        VORACIOUS_HATCHLING,
        "Voracious Hatchling",
        "{3}{W/B}",
        &["Elemental"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(4),
        condition: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::White)),
            vec![],
            remove(),
        )
        .with_text("Whenever you cast a white spell, remove a -1/-1 counter from this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Black)),
            vec![],
            remove(),
        )
        .with_text("Whenever you cast a black spell, remove a -1/-1 counter from this creature."),
    )
}
