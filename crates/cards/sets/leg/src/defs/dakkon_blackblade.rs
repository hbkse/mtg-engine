use crate::helpers::*;
use crate::ids::DAKKON_BLACKBLADE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Dakkon Blackblade: Dakkon Blackblade's power and toughness are each equal to the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::creature(
        DAKKON_BLACKBLADE,
        "Dakkon Blackblade",
        "{2}{W}{U}{U}{B}",
        &["Human", "Warrior"],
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
}
