use crate::helpers::*;
use crate::ids::GLINTING_CREEPER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Glinting Creeper: Converge — This creature enters with two +1/+1 counters on it for each color of mana spent to cast it.
// This creature can't be blocked by creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLINTING_CREEPER,
        "Glinting Creeper",
        "{4}{G}",
        &["Plant"],
        0,
        0,
    )
    // Converge (rule 614.1c).
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Scaled(Box::new(colors_spent()), 2),
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
}
