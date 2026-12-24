use crate::ids::VIGEAN_HYDROPON;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Vigean Hydropon: Graft 5 (This creature enters with five +1/+1 counters on it. Whenever another creature enters, you may move a +1/+1 counter from this creature onto it.)
// This creature can't attack or block.
pub fn card() -> CardDefinition {
    let cant = |restriction: Restriction| {
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction,
        })
    };
    CardDefinition::creature(
        VIGEAN_HYDROPON,
        "Vigean Hydropon",
        "{1}{G}{U}",
        &["Plant", "Mutant"],
        0,
        0,
    )
    .graft(5)
    .with_ability(cant(Restriction::CantAttack))
    .with_ability(cant(Restriction::CantBlock))
}
