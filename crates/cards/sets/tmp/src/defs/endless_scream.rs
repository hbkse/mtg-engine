use crate::helpers::*;
use crate::ids::ENDLESS_SCREAM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Endless Scream: Enchant creature
// This Aura enters with X scream counters on it.
// Enchanted creature gets +1/+0 for each scream counter on this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ENDLESS_SCREAM,
        "Endless Scream",
        "{X}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("scream"),
        count: Amount::X,
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(named("scream")),
        },
        toughness: Amount::Fixed(0),
    }))
}
