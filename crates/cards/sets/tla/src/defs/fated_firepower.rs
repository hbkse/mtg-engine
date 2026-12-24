use crate::helpers::*;
use crate::ids::FATED_FIREPOWER;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fated Firepower: Flash
// This enchantment enters with X fire counters on it.
// If a source you control would deal damage to an opponent or a permanent an opponent controls, it deals that much damage plus an amount of damage equal to the number of fire counters on this enchantment instead.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FATED_FIREPOWER, "Fated Firepower", "{X}{R}{R}{R}")
        .with_keywords(&[Flash])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("fire"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                opponents_only: true,
                to_player: None,
                combat: None,
                to: None,
            },
            instead: Instead::Plus(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("fire")),
            }),
        }))
}
