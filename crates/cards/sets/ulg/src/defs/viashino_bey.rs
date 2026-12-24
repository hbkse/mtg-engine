use crate::helpers::*;
use crate::ids::VIASHINO_BEY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Viashino Bey: If this creature attacks, all creatures you control attack if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VIASHINO_BEY, "Viashino Bey", "{2}{R}{R}", &["Lizard"], 4, 3)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: creatures_you_control(),
            restriction: Restriction::AttacksIfAbleIfAnyAttacks(ObjectFilter::attached_self()),
        }))
}
