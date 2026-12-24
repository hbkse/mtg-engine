use crate::helpers::*;
use crate::ids::RAMROLLER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Ramroller: This creature attacks each combat if able.
// This creature gets +2/+0 as long as you control another artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMROLLER, "Ramroller", "{3}", &["Juggernaut"], 2, 3)
        .also_type(Artifact)
        // Rule 508.1d: a requirement on attacking.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(self_static(
            you_control_one(
                ObjectFilter::permanent()
                    .with_type(Artifact)
                    .you_control()
                    .other(),
            ),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
}
