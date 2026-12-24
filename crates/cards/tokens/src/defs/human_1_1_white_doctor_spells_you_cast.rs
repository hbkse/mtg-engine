use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// "A 1/1 white Human creature token with 'Doctor spells you cast cost {1}
/// less to cast.'"
pub fn token() -> CardDefinition {
    creature("Human", &[Color::White], &["Human"], 1, 1).with_ability(Ability::Static(
        StaticAbility::CostReduction {
            spells: ObjectFilter::spell().subtype("Doctor"),
            amount: 1,
            per: None,
        },
    ))
}
