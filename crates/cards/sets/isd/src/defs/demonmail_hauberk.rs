use crate::ids::DEMONMAIL_HAUBERK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Demonmail Hauberk: Equipped creature gets +4/+2.
// Equip—Sacrifice a creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEMONMAIL_HAUBERK, "Demonmail Hauberk", "{4}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 4, 2))
        // Rule 702.6a: an equip cost that isn't mana.
        .with_ability(Ability::equip_with(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            "Sacrifice a creature",
            false,
        ))
}
