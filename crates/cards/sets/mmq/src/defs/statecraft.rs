use crate::helpers::*;
use crate::ids::STATECRAFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Statecraft: Prevent all combat damage that would be dealt to and dealt by creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(STATECRAFT, "Statecraft", "{3}{U}")
        .with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: Some(true),
            to: Some(creatures_you_control()),
            from: None,
            to_player: None,
            amount: Default::default(),
        }))
        .with_ability(Ability::Static(StaticAbility::Prevent {
            then: None,
            combat: Some(true),
            to: None,
            from: Some(creatures_you_control()),
            to_player: None,
            amount: Default::default(),
        }))
}
