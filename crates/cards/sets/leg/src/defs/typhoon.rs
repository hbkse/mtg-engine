use crate::helpers::*;
use crate::ids::TYPHOON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Typhoon: Typhoon deals damage to each opponent equal to the number of Islands that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TYPHOON, "Typhoon", "{2}{G}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Players(PlayerRef::EachOpponent),
            amount: count(
                ObjectFilter::permanent()
                    .subtype("Island")
                    .opponent_controls(),
            ),
        },
    )
}
