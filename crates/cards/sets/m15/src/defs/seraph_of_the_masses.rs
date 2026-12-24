use crate::helpers::*;
use crate::ids::SERAPH_OF_THE_MASSES;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Seraph of the Masses: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Flying
// Seraph of the Masses's power and toughness are each equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERAPH_OF_THE_MASSES,
        "Seraph of the Masses",
        "{5}{W}{W}",
        &["Angel"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Convoke, Flying])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        },
    ))
}
