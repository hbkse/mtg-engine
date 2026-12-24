use crate::helpers::*;
use crate::ids::GEARSMITH_GUARDIAN;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Gearsmith Guardian: This creature gets +2/+0 as long as you control a blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEARSMITH_GUARDIAN,
        "Gearsmith Guardian",
        "{5}",
        &["Construct"],
        3,
        5,
    )
    .also_type(Artifact)
    .with_ability(self_static(
        you_control_one(ObjectFilter::creature().color(Color::Blue).you_control()),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
}
