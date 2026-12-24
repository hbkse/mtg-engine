use crate::helpers::*;
use crate::ids::REVIVING_MELODY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reviving Melody: Choose one or both —
// • Return target creature card from your graveyard to your hand.
// • Return target enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REVIVING_MELODY, "Reviving Melody", "{2}{G}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .with_type(CardType::Enchantment),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
