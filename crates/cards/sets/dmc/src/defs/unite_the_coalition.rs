use crate::helpers::*;
use crate::ids::UNITE_THE_COALITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Unite the Coalition: Choose five. You may choose the same mode more than once.
// • Target permanent phases out.
// • Target player draws a card.
// • Exile target player's graveyard.
// • Unite the Coalition deals 2 damage to any target.
// • Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        UNITE_THE_COALITION,
        "Unite the Coalition",
        "{2}{W}{U}{B}{R}{G}",
    )
    .modal_choose(
        5,
        true,
        vec![
            (
                vec![TargetSpec::permanent()],
                Effect::phase_out(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::player()],
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            ),
            (
                vec![TargetSpec::player()],
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
                )),
            ),
            (vec![TargetSpec::any_target()], Effect::damage(2, 0)),
            (
                vec![TargetSpec::object(artifact_or_enchantment())],
                Effect::Destroy(Objects::Target(0)),
            ),
        ],
    )
}
