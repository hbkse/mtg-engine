use crate::helpers::*;
use crate::ids::AID_THE_FALLEN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aid the Fallen: Choose one or both —
// • Return target creature card from your graveyard to your hand.
// • Return target planeswalker card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AID_THE_FALLEN, "Aid the Fallen", "{1}{B}")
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
                            .with_type(CardType::Planeswalker),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
