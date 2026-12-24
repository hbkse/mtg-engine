use crate::helpers::*;
use crate::ids::REMEMBER_THE_FALLEN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Remember the Fallen: Choose one or both —
// • Return target creature card from your graveyard to your hand.
// • Return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REMEMBER_THE_FALLEN, "Remember the Fallen", "{2}{W}")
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
                            .you_own()
                            .with_type(CardType::Artifact),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
