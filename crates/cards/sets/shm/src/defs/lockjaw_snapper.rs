use crate::ids::LOCKJAW_SNAPPER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Lockjaw Snapper: Wither (This deals damage to creatures in the form of -1/-1 counters.)
// When this creature dies, put a -1/-1 counter on each creature with a -1/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LOCKJAW_SNAPPER, "Lockjaw Snapper", "{4}", &["Scarecrow"], 2, 2)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Wither])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                // One new counter each, however many they have.
                Effect::PutCounters {
                    on: Objects::Matching(
                        ObjectFilter::creature().with_counter(CounterKind::MinusOneMinusOne),
                    ),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this creature dies, put a -1/-1 counter on each creature with a -1/-1 counter on it."),
        )
}
