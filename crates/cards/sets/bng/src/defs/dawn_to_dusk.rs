use crate::ids::DAWN_TO_DUSK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dawn to Dusk: Choose one or both —
// • Return target enchantment card from your graveyard to your hand.
// • Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAWN_TO_DUSK, "Dawn to Dusk", "{2}{W}{W}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_own()
                            .with_type(CardType::Enchantment),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
