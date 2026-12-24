use crate::ids::BONESCYTHE_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bonescythe Sliver: Sliver creatures you control have double strike. (They deal both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BONESCYTHE_SLIVER,
        "Bonescythe Sliver",
        "{3}{W}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver").you_control(),
        Keyword::DoubleStrike,
    ))
}
