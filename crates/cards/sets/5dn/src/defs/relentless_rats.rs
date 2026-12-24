use crate::helpers::*;
use crate::ids::RELENTLESS_RATS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Relentless Rats: This creature gets +1/+1 for each other creature on the battlefield named Relentless Rats.
// A deck can have any number of cards named Relentless Rats.
pub fn card() -> CardDefinition {
    let others = || count(ObjectFilter::creature().named("Relentless Rats").other());
    CardDefinition::creature(
        RELENTLESS_RATS,
        "Relentless Rats",
        "{1}{B}{B}",
        &["Rat"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: others(),
        toughness: others(),
    }))
}
