use crate::helpers::*;
use crate::ids::FURNACE_STRIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Furnace Strider: This creature enters with two oil counters on it.
// Remove an oil counter from this creature: Target creature you control gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURNACE_STRIDER,
        "Furnace Strider",
        "{4}{R}",
        &["Phyrexian", "Beast"],
        4,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: oil(),
        count: Amount::Fixed(2),
        condition: None,
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::RemoveCounters {
                counter: oil(),
                count: 1,
            }],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
        )
        .with_text("Remove an oil counter from this creature: Target creature you control gains haste until end of turn."),
    )
}
