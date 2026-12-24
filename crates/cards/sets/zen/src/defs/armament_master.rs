use crate::helpers::*;
use crate::ids::ARMAMENT_MASTER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Armament Master: Other Kor creatures you control get +2/+2 for each Equipment attached to this creature.
pub fn card() -> CardDefinition {
    let bonus = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .subtype("Equipment")
                    .attached_to_this(),
            )),
            2,
        )
    };
    CardDefinition::creature(
        ARMAMENT_MASTER,
        "Armament Master",
        "{W}{W}",
        &["Kor", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature()
            .you_control()
            .subtype("Kor")
            .other(),
        power: bonus(),
        toughness: bonus(),
    }))
}
