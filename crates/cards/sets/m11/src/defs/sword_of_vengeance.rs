use crate::ids::SWORD_OF_VENGEANCE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sword of Vengeance: Equipped creature gets +2/+0 and has first strike, vigilance, trample, and haste.
// Equip {3}
pub fn card() -> CardDefinition {
    let mut card =
        CardDefinition::equipment(SWORD_OF_VENGEANCE, "Sword of Vengeance", "{3}", "{3}")
            .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0));
    for keyword in [FirstStrike, Vigilance, Trample, Haste] {
        card = card.with_ability(Ability::grant(ObjectFilter::attached(), keyword));
    }
    card
}
