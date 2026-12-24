use crate::helpers::*;
use crate::ids::DEITY_OF_SCARS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Deity of Scars: Trample
// This creature enters with two -1/-1 counters on it.
// {B/G}, Remove a -1/-1 counter from this creature: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEITY_OF_SCARS,
        "Deity of Scars",
        "{B/G}{B/G}{B/G}{B/G}{B/G}",
        &["Spirit", "Avatar"],
        7,
        7,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::MinusOneMinusOne,
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![
                mana("{B/G}"),
                Cost::remove_counters_from(
                    ObjectFilter::attached_self(),
                    CounterKind::MinusOneMinusOne,
                    1,
                ),
            ],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B/G}, Remove a -1/-1 counter from this creature: Regenerate this creature."),
    )
}
