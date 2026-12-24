use crate::ids::INQUISITORS_FLAIL;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Inquisitor's Flail: If equipped creature would deal combat damage, it deals double that damage instead.
// If another creature would deal combat damage to equipped creature, it deals double that damage to equipped creature instead.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(INQUISITORS_FLAIL, "Inquisitor's Flail", "{2}", "{2}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: None,
                source: ObjectFilter::attached(),
                opponents_only: false,
                to_player: None,
                combat: Some(true),
            },
            instead: Instead::Double,
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                to: Some(ObjectFilter::attached()),
                source: ObjectFilter::creature().except(ObjectFilter::attached()),
                opponents_only: false,
                to_player: None,
                combat: Some(true),
            },
            instead: Instead::Double,
        }))
}
