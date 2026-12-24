use crate::helpers::*;
use crate::ids::CLOUDREACH_CAVALRY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cloudreach Cavalry: As long as you control a Bird, this creature gets +2/+2 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDREACH_CAVALRY,
        "Cloudreach Cavalry",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(self_static(
        you_control_one(of_type("Bird")),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        you_control_one(of_type("Bird")),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
