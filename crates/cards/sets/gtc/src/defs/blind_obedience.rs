use crate::helpers::*;
use crate::ids::BLIND_OBEDIENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Blind Obedience: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// Artifacts and creatures your opponents control enter tapped.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLIND_OBEDIENCE, "Blind Obedience", "{1}{W}")
        .with_ability(Ability::extort())
        .with_ability(Ability::Static(StaticAbility::EntersTapped {
            filter: artifact_or_creature().opponent_controls(),
        }))
}
