use crate::helpers::*;
use crate::ids::MATCA_RIOTERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Matca Rioters: Domain — Matca Rioters's power and toughness are each equal to the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MATCA_RIOTERS,
        "Matca Rioters",
        "{2}{G}",
        &["Human", "Warrior"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: domain(),
            toughness: domain(),
        },
    ))
}
