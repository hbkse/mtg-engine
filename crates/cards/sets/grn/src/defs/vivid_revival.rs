use crate::ids::VIVID_REVIVAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vivid Revival: Return up to three target multicolored cards from your graveyard to your hand. Exile Vivid Revival.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VIVID_REVIVAL, "Vivid Revival", "{4}{G}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .multicolored(),
            )
            .up_to(Amount::Fixed(3)),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            // The last instruction: it's exiled instead of going to the
            // graveyard.
            Effect::exile(Objects::This),
        ]),
    )
}
