use crate::helpers::*;
use crate::ids::AN_HAVVA_CONSTABLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// An-Havva Constable: An-Havva Constable's toughness is equal to 1 plus the number of green creatures on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AN_HAVVA_CONSTABLE,
        "An-Havva Constable",
        "{1}{G}{G}",
        &["Human"],
        2,
        1,
    )
    .star_pt(false, true)
    // Rule 604.3: a characteristic-defining ability (it counts itself).
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Fixed(2),
            toughness: Amount::Plus(
                Box::new(count(ObjectFilter::creature().color(Color::Green))),
                1,
            ),
        },
    ))
}
