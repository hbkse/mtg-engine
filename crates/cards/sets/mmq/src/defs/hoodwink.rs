use crate::ids::HOODWINK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hoodwink: Return target artifact, enchantment, or land to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOODWINK, "Hoodwink", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
            CardType::Artifact,
            CardType::Enchantment,
            CardType::Land,
        ]))],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
