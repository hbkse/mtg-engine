use crate::helpers::*;
use crate::ids::DRAGONSGUARD_ELITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Dragonsguard Elite: Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this creature.
// {4}{G}{G}: Double the number of +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRAGONSGUARD_ELITE,
        "Dragonsguard Elite",
        "{1}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(magecraft(), vec![], plus_one_counter(Objects::This))
            .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}{G}")],
            vec![],
            Effect::DoubleCounters {
                on: Objects::This,
                counter: Some(CounterKind::PlusOnePlusOne),
            },
        )
        .with_text("{4}{G}{G}: Double the number of +1/+1 counters on this creature."),
    )
}
