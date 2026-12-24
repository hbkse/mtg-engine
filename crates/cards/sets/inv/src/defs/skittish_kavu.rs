use crate::helpers::*;
use crate::ids::SKITTISH_KAVU;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Skittish Kavu: This creature gets +1/+1 as long as no opponent controls a white or blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKITTISH_KAVU, "Skittish Kavu", "{1}{R}", &["Kavu"], 1, 1)
        .with_ability(self_static(
            Condition::Not(Box::new(one_exists(
                ObjectFilter::creature().opponent_controls().any_of(vec![
                    ObjectFilter::creature().color(Color::White),
                    ObjectFilter::creature().color(Color::Blue),
                ]),
            ))),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        ))
}
