use crate::helpers::*;
use crate::ids::SKIRK_OUTRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Skirk Outrider: As long as you control a Beast, this creature gets +2/+2 and has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRK_OUTRIDER,
        "Skirk Outrider",
        "{3}{R}",
        &["Goblin"],
        2,
        2,
    )
    .with_ability(self_static(
        you_control_one(of_type("Beast")),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        you_control_one(of_type("Beast")),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
