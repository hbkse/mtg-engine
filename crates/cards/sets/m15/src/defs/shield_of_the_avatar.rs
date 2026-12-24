use crate::helpers::*;
use crate::ids::SHIELD_OF_THE_AVATAR;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Shield of the Avatar: If a source would deal damage to equipped creature, prevent X of that damage, where X is the number of creatures you control.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHIELD_OF_THE_AVATAR, "Shield of the Avatar", "{1}")
        .with_subtypes(&["Equipment"])
        // Rule 615.10: X is counted as the damage would be dealt.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached()),
            to_player: None,
            from: None,
            amount: PreventionAmount::N(count(ObjectFilter::creature().you_control())),
            then: None,
        }))
        .with_ability(Ability::equip("{2}"))
}
