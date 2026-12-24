use crate::helpers::*;
use crate::ids::IMMOLATING_GYRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};

// Immolating Gyre: Immolating Gyre deals X damage to each creature and planeswalker you don't control, where X is the number of instant and sorcery cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMMOLATING_GYRE, "Immolating Gyre", "{4}{R}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Each(creature_or_planeswalker().opponent_controls()),
            amount: count(instant_or_sorcery_in_your_graveyard()),
        },
    )
}
