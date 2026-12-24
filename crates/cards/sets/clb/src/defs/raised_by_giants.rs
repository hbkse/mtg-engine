use crate::helpers::*;
use crate::ids::RAISED_BY_GIANTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;

// Raised by Giants: Commander creatures you own have base power and toughness 10/10 and are Giants in addition to their other types.
pub fn card() -> CardDefinition {
    background(RAISED_BY_GIANTS, "Raised by Giants", "{5}{G}").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter: commander_creatures_you_own(),
            changes: CharacteristicChanges {
                set_base_pt: Some((10, 10)),
                add_subtypes: strings(&["Giant"]),
                ..Default::default()
            },
        },
    ))
}
