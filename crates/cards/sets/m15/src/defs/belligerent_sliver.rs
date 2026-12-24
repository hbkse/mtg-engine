use crate::ids::BELLIGERENT_SLIVER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Belligerent Sliver: Sliver creatures you control have menace. (They can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELLIGERENT_SLIVER,
        "Belligerent Sliver",
        "{2}{R}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Sliver").you_control(),
        Keyword::Menace,
    ))
}
