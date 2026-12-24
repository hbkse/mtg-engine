use crate::helpers::*;
use crate::ids::ZENDIKAR_INCARNATE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Zendikar Incarnate: Zendikar Incarnate's power is equal to the number of lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZENDIKAR_INCARNATE,
        "Zendikar Incarnate",
        "{2}{R}{G}",
        &["Elemental"],
        0,
        4,
    )
    .star_pt(true, false)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            ),
            toughness: Amount::Fixed(4),
        },
    ))
}
