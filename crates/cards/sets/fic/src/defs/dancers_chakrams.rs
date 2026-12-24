use crate::helpers::*;
use crate::ids::DANCERS_CHAKRAMS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Dancer's Chakrams: Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach this to it.)
// Equipped creature gets +2/+2, has lifelink and "Other commanders you control get +2/+2 and have lifelink," and is a Performer in addition to its other types.
// Krishna — Equip {3}
pub fn card() -> CardDefinition {
    // Relative to the equipped creature, whose ability it is.
    let other_commanders = || ObjectFilter::permanent().commander().you_control().other();
    CardDefinition::equipment(DANCERS_CHAKRAMS, "Dancer's Chakrams", "{3}{W}", "{3}")
        .with_ability(Ability::job_select())
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::anthem(other_commanders(), 2, 2),
        ))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::grant(other_commanders(), Keyword::Lifelink),
        ))
        .with_ability(becomes(CharacteristicChanges {
            add_subtypes: strings(&["Performer"]),
            ..Default::default()
        }))
}
