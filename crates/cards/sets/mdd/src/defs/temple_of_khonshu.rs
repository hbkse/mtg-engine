use crate::helpers::*;
use crate::ids::TEMPLE_OF_KHONSHU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Temple of Khonshu: This land enters tapped unless you control a Dimension.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(TEMPLE_OF_KHONSHU, "Temple of Khonshu")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Dimension").you_control(),
        )))
        .with_ability(Ability::tap_for_mana_of_choice(&[
            ManaType::White,
            ManaType::Black,
        ]))
}
