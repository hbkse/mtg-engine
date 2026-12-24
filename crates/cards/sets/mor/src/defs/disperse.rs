use crate::ids::DISPERSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Disperse: Return target nonland permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISPERSE, "Disperse", "{1}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_type(CardType::Land),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
