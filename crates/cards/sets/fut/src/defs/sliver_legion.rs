use crate::helpers::*;
use crate::ids::SLIVER_LEGION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Sliver Legion: All Sliver creatures get +1/+1 for each other Sliver on the battlefield.
pub fn card() -> CardDefinition {
    // Every affected creature is a Sliver, so "each other Sliver" is every
    // Sliver on the battlefield less that creature itself.
    let others = || {
        Amount::Minus(
            Box::new(count(ObjectFilter::permanent().subtype("Sliver"))),
            Box::new(Amount::Fixed(1)),
        )
    };
    CardDefinition::creature(
        SLIVER_LEGION,
        "Sliver Legion",
        "{W}{U}{B}{R}{G}",
        &["Sliver"],
        7,
        7,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature().subtype("Sliver"),
        power: others(),
        toughness: others(),
    }))
}
