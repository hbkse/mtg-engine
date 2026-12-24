use crate::helpers::*;
use crate::ids::ASHAYA_SOUL_OF_THE_WILD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Ashaya, Soul of the Wild: Ashaya's power and toughness are each equal to the number of lands you control.
// Nontoken creatures you control are Forest lands in addition to their other types. (They're still affected by summoning sickness.)
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        ASHAYA_SOUL_OF_THE_WILD,
        "Ashaya, Soul of the Wild",
        "{3}{G}{G}",
        &["Elemental"],
        0,
        0,
    )
    .legendary()
    .star_pt(true, true)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: lands(),
            toughness: lands(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: creatures_you_control().token(false),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Land],
            add_subtypes: strings(&["Forest"]),
            ..Default::default()
        },
    }))
}
