use crate::helpers::*;
use crate::ids::MARAXUS_OF_KELD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Maraxus of Keld: Maraxus's power and toughness are each equal to the number of untapped artifacts, creatures, and lands you control.
pub fn card() -> CardDefinition {
    let untapped = || {
        count(
            ObjectFilter::permanent()
                .any_type(&[CardType::Artifact, CardType::Creature, CardType::Land])
                .you_control()
                .tapped(false),
        )
    };
    CardDefinition::creature(
        MARAXUS_OF_KELD,
        "Maraxus of Keld",
        "{4}{R}{R}",
        &["Human", "Warrior"],
        0,
        0,
    )
    .star_pt(true, true)
    .legendary()
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: untapped(),
            toughness: untapped(),
        },
    ))
}
