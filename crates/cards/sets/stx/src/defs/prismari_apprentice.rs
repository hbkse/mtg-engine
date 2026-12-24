use crate::helpers::*;
use crate::ids::PRISMARI_APPRENTICE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Prismari Apprentice: Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature can't be blocked this turn. If that spell has mana value 5 or greater, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRISMARI_APPRENTICE,
        "Prismari Apprentice",
        "{U}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![],
            Effect::seq(vec![
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::in_zone(FilterZone::Any).min_mana_value(5),
                    },
                    Effect::plus_one_counters_on_self(1),
                ),
            ]),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature can't be blocked this turn. If that spell has mana value 5 or greater, put a +1/+1 counter on this creature."),
    )
}
