use crate::helpers::*;
use crate::ids::BORDERLAND_BEHEMOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Borderland Behemoth: Trample
// This creature gets +4/+4 for each other Giant you control.
pub fn card() -> CardDefinition {
    let per_giant = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .subtype("Giant")
                    .you_control()
                    .other(),
            )),
            4,
        )
    };
    CardDefinition::creature(
        BORDERLAND_BEHEMOTH,
        "Borderland Behemoth",
        "{5}{R}{R}",
        &["Giant", "Warrior"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: per_giant(),
        toughness: per_giant(),
    }))
}
