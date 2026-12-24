use crate::helpers::*;
use crate::ids::THRASH_OF_RAPTORS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thrash of Raptors: As long as you control another Dinosaur, this creature gets +2/+0 and has trample.
pub fn card() -> CardDefinition {
    let dinosaur = || {
        you_control_one(
            ObjectFilter::permanent()
                .subtype("Dinosaur")
                .you_control()
                .other(),
        )
    };
    CardDefinition::creature(
        THRASH_OF_RAPTORS,
        "Thrash of Raptors",
        "{3}{R}",
        &["Dinosaur"],
        3,
        3,
    )
    .with_ability(self_static(
        dinosaur(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        dinosaur(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
