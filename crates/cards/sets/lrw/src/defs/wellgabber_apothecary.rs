use crate::helpers::*;
use crate::ids::WELLGABBER_APOTHECARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wellgabber Apothecary: {1}{W}: Prevent all damage that would be dealt to target tapped Merfolk or Kithkin creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WELLGABBER_APOTHECARY,
        "Wellgabber Apothecary",
        "{4}{W}",
        &["Merfolk", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .tapped(true)
                    .subtype("Merfolk")
                    .subtype("Kithkin"),
            )],
            DamageShield::to(DamageTo::Target(0)).effect(),
        )
        .with_text("{1}{W}: Prevent all damage that would be dealt to target tapped Merfolk or Kithkin creature this turn."),
    )
}
