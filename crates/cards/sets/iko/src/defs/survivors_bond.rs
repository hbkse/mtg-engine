use crate::helpers::*;
use crate::ids::SURVIVORS_BOND;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Survivors' Bond: Choose one or both —
// • Return target Human creature card from your graveyard to your hand.
// • Return target non-Human creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SURVIVORS_BOND, "Survivors' Bond", "{1}{G}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(
                        creature_card_in_your_graveyard().subtype("Human"),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        creature_card_in_your_graveyard().not_subtype("Human"),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
