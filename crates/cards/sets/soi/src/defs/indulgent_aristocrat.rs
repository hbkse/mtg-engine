use crate::helpers::*;
use crate::ids::INDULGENT_ARISTOCRAT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Indulgent Aristocrat: Lifelink
// {2}, Sacrifice a creature: Put a +1/+1 counter on each Vampire you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDULGENT_ARISTOCRAT,
        "Indulgent Aristocrat",
        "{B}",
        &["Vampire", "Noble"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![],
            put_counters(
                Objects::Matching(ObjectFilter::permanent().subtype("Vampire").you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("{2}, Sacrifice a creature: Put a +1/+1 counter on each Vampire you control."),
    )
}
