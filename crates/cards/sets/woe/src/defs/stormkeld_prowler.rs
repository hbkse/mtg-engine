use crate::helpers::*;
use crate::ids::STORMKELD_PROWLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Stormkeld Prowler: Whenever you cast a spell with mana value 5 or greater, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMKELD_PROWLER,
        "Stormkeld Prowler",
        "{1}{U}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(5)),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("Whenever you cast a spell with mana value 5 or greater, put two +1/+1 counters on this creature."),
    )
}
