use crate::helpers::*;
use crate::ids::DARK_KNIGHTS_GREATSWORD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Dark Knight's Greatsword: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +3/+0 and is a Knight in addition to its other types.
// Chaosbringer — Equip—Pay 3 life. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        DARK_KNIGHTS_GREATSWORD,
        "Dark Knight's Greatsword",
        "{2}{B}",
    )
    .with_subtypes(&["Equipment"])
    .with_ability(Ability::job_select())
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
    .with_ability(becomes(CharacteristicChanges {
        add_subtypes: strings(&["Knight"]),
        ..Default::default()
    }))
    .with_ability(Ability::equip_with(
        vec![Cost::PayLife(3)],
        "Pay 3 life",
        true,
    ))
}
