use crate::helpers::*;
use crate::ids::SWAMPBENDERS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Swampbenders: Swampbenders's power and toughness are each equal to the number of Swamps on the battlefield.
// Lands you control are Swamps in addition to their other types.
pub fn card() -> CardDefinition {
    let swamps = || count(ObjectFilter::permanent().subtype("Swamp"));

    CardDefinition::creature(
        SWAMPBENDERS,
        "Swampbenders",
        "{4}{G}{G}",
        &["Human", "Druid", "Ally"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: swamps(),
            toughness: swamps(),
        },
    ))
    // Rule 305.7: an added basic land type brings its mana ability.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Swamp".to_string()],
            ..Default::default()
        },
    }))
}
