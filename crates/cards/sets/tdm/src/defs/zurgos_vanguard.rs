use crate::helpers::*;
use crate::ids::ZURGOS_VANGUARD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Zurgo's Vanguard: Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior creature token. Sacrifice it at the beginning of the next end step.)
// Zurgo's Vanguard's power is equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZURGOS_VANGUARD,
        "Zurgo's Vanguard",
        "{2}{R}",
        &["Dog", "Soldier"],
        0,
        3,
    )
    .star_pt(true, false)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(Ability::mobilize(1))
}
