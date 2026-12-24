use crate::ids::CYCLONIC_RIFT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cyclonic Rift: Return target nonland permanent you don't control to its owner's hand.
// Overload {6}{U} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(CYCLONIC_RIFT, "Cyclonic Rift", "{1}{U}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .not_type(CardType::Land)
                    .opponent_controls(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_overload(
            "{6}{U}",
            Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::permanent()
                    .not_type(CardType::Land)
                    .opponent_controls(),
            )),
        )
}
