use crate::helpers::*;
use crate::ids::EKTHI_CONTAMINATOR_PRIEST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Ekthi, Contaminator Priest: Other Phyrexians you control get +1/+1.
// Each Equipment you control has living weapon. (Whenever an Equipment you control enters, create a 0/0 black Phyrexian Germ creature token, then attach that Equipment to it.)
pub fn card() -> CardDefinition {
    let equipment = || ObjectFilter::permanent().subtype("Equipment").you_control();
    CardDefinition::creature(
        EKTHI_CONTAMINATOR_PRIEST,
        "Ekthi, Contaminator Priest",
        "{3}{W}",
        &["Phyrexian", "Cleric"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Phyrexian")
            .you_control()
            .other(),
        1,
        1,
    ))
    // Rule 702.92a: living weapon is a triggered ability of the Equipment, which it has as it enters (603.6a, 611.3).
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: equipment(),
        ability: Box::new(living_weapon()),
    }))
}
