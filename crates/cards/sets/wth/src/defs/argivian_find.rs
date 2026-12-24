use crate::ids::ARGIVIAN_FIND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Argivian Find: Return target artifact or enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARGIVIAN_FIND, "Argivian Find", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .any_type(&[CardType::Artifact, CardType::Enchantment]),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
