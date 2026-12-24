use crate::ids::MIDNIGHT_BANSHEE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Midnight Banshee: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// At the beginning of your upkeep, put a -1/-1 counter on each nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MIDNIGHT_BANSHEE,
        "Midnight Banshee",
        "{3}{B}{B}{B}",
        &["Spirit"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Wither])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(ObjectFilter::creature().not_color(Color::Black)),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "At the beginning of your upkeep, put a -1/-1 counter on each nonblack creature.",
        ),
    )
}
