use crate::ids::SHIELD_OF_THE_REALM;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Shield of the Realm: If a source would deal damage to equipped creature, prevent 2 of that damage.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SHIELD_OF_THE_REALM, "Shield of the Realm", "{2}", "{1}")
        // Rule 615.10: 2 of each damage event.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached()),
            to_player: None,
            from: None,
            amount: PreventionAmount::N(Amount::Fixed(2)),
            then: None,
        }))
}
