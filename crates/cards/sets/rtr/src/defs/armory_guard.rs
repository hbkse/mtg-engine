use crate::helpers::*;
use crate::ids::ARMORY_GUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Armory Guard: This creature has vigilance as long as you control a Gate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORY_GUARD,
        "Armory Guard",
        "{3}{W}",
        &["Giant", "Soldier"],
        2,
        5,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().you_control().subtype("Gate"), 1),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
}
