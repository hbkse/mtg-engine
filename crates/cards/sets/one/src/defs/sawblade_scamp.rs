use crate::helpers::*;
use crate::ids::SAWBLADE_SCAMP;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Sawblade Scamp: Haste
// Whenever you cast a noncreature spell, put an oil counter on this creature.
// {T}, Remove an oil counter from this creature: It deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAWBLADE_SCAMP,
        "Sawblade Scamp",
        "{R}",
        &["Phyrexian", "Beast"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever you cast a noncreature spell, put an oil counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::RemoveCounters {
                    counter: oil(),
                    count: 1,
                },
            ],
            vec![],
            damage_each_opponent(1),
        )
        .with_text(
            "{T}, Remove an oil counter from this creature: It deals 1 damage to each opponent.",
        ),
    )
}
