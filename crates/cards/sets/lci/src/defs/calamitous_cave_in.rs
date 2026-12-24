use crate::helpers::*;
use crate::ids::CALAMITOUS_CAVE_IN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Calamitous Cave-In: Calamitous Cave-In deals X damage to each creature and each planeswalker, where X is the number of Caves you control plus the number of Cave cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CALAMITOUS_CAVE_IN, "Calamitous Cave-In", "{3}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(creature_or_planeswalker()),
            amount: count(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::permanent().you_control().subtype("Cave"),
                ObjectFilter::card_in_graveyard().you_own().subtype("Cave"),
            ])),
        },
    )
}
