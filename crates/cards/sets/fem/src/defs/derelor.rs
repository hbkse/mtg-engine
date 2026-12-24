use crate::ids::DERELOR;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Derelor: Black spells you cast cost {B} more to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DERELOR, "Derelor", "{3}{B}", &["Thrull"], 4, 4).with_ability(
        Ability::Static(StaticAbility::CostIncreaseMana {
            spells: ObjectFilter::spell().color(Color::Black).you_control(),
            mana: ManaCost::parse("{B}").unwrap(),
        }),
    )
}
