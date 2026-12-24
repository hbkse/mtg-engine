use crate::helpers::*;
use crate::ids::UNCIVIL_UNREST;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Uncivil Unrest: Nontoken creatures you control have riot. (They enter with your choice of a +1/+1 counter or haste.)
// If a creature you control with a +1/+1 counter on it would deal damage to a permanent or player, it deals double that damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(UNCIVIL_UNREST, "Uncivil Unrest", "{4}{R}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control().token(false),
            ability: Box::new(Ability::riot()),
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                opponents_only: false,
                to_player: None,
                combat: None,
            },
            instead: Instead::Double,
        }))
}
