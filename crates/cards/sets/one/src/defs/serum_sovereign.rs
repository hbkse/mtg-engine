use crate::helpers::*;
use crate::ids::SERUM_SOVEREIGN;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Serum Sovereign: Flying
// Whenever you cast a noncreature spell, put an oil counter on this creature.
// {U}, Remove an oil counter from this creature: Draw a card, then scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERUM_SOVEREIGN,
        "Serum Sovereign",
        "{4}{U}",
        &["Phyrexian", "Sphinx"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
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
                mana("{U}"),
                Cost::RemoveCounters {
                    counter: oil(),
                    count: 1,
                },
            ],
            vec![],
            Effect::seq(vec![Effect::draw(1), Effect::scry(2)]),
        )
        .with_text("{U}, Remove an oil counter from this creature: Draw a card, then scry 2."),
    )
}
