use crate::helpers::*;
use crate::ids::GRATUITOUS_VIOLENCE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Gratuitous Violence: If a creature you control would deal damage to a permanent or player, it deals double that damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRATUITOUS_VIOLENCE, "Gratuitous Violence", "{2}{R}{R}{R}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: creatures_you_control(),
                opponents_only: false,
                to_player: None,
                combat: None,
            },
            instead: Instead::Double,
        }))
}
