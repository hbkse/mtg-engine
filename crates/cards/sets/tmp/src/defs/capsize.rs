use crate::ids::CAPSIZE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Capsize: Buyback {3} (You may pay an additional {3} as you cast this spell. If you do, put this card into your hand as it resolves.)
// Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CAPSIZE, "Capsize", "{1}{U}{U}")
        .with_ability(Ability::buyback("{3}"))
        .spell(
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
