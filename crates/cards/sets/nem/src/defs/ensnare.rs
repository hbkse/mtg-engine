use crate::helpers::*;
use crate::ids::ENSNARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ensnare: You may return two Islands you control to their owner's hand rather than pay this spell's mana cost.
// Tap all creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ENSNARE, "Ensnare", "{3}{U}")
        // Rule 118.9: an alternative cost.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![Cost::ReturnMatching {
                filter: ObjectFilter::permanent().subtype("Island").you_control(),
                count: 2,
            }],
            spend_only_mana_from: None,
        })
        .spell(
            vec![],
            Effect::Tap(Objects::Matching(ObjectFilter::creature())),
        )
}
