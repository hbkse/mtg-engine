use crate::helpers::*;
use crate::ids::ADVENTURING_GEAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Adventuring Gear: Landfall — Whenever a land you control enters, equipped creature gets +2/+2 until end of turn. Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ADVENTURING_GEAR, "Adventuring Gear", "{1}", "{1}").with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(ObjectFilter::attached()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(2),
            },
        ).with_text("Landfall — Whenever a land you control enters, equipped creature gets +2/+2 until end of turn.")
    )
}
