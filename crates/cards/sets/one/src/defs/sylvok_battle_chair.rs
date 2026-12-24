use crate::helpers::*;
use crate::ids::SYLVOK_BATTLE_CHAIR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sylvok Battle-Chair: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// Equipped creature gets +4/+4 and has trample.
// Equip {5}{G}{G}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        SYLVOK_BATTLE_CHAIR,
        "Sylvok Battle-Chair",
        "{4}{G}{G}",
        "{5}{G}{G}",
    )
    .with_ability(for_mirrodin())
    .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 4))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
