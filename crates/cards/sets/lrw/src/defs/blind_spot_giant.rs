use crate::helpers::*;
use crate::ids::BLIND_SPOT_GIANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blind-Spot Giant: This creature can't attack or block unless you control another Giant.
pub fn card() -> CardDefinition {
    let no_other_giant = Condition::Not(Box::new(you_control_one(
        ObjectFilter::permanent().subtype("Giant").other(),
    )));
    CardDefinition::creature(
        BLIND_SPOT_GIANT,
        "Blind-Spot Giant",
        "{2}{R}",
        &["Giant", "Warrior"],
        4,
        3,
    )
    // Rules 508.1c / 509.1b: judged as attackers and blockers are declared.
    .with_ability(self_static(
        no_other_giant.clone(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
    .with_ability(self_static(
        no_other_giant,
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    ))
}
