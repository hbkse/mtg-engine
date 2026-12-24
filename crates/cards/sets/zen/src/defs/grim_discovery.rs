use crate::helpers::*;
use crate::ids::GRIM_DISCOVERY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grim Discovery: Choose one or both —
// • Return target creature card from your graveyard to your hand.
// • Return target land card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRIM_DISCOVERY, "Grim Discovery", "{1}{B}")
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
                            .with_type(CardType::Land)
                            .you_own(),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
