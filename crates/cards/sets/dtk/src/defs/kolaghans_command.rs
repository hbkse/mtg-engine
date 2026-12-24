use crate::ids::KOLAGHANS_COMMAND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kolaghan's Command: Choose two —
// • Return target creature card from your graveyard to your hand.
// • Target player discards a card.
// • Destroy target artifact.
// • Kolaghan's Command deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KOLAGHANS_COMMAND, "Kolaghan's Command", "{1}{B}{R}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .you_control(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::player()],
                Effect::Discard {
                    player: PlayerRef::Target(0),
                    count: Some(mtg_engine_core::effect::Amount::Fixed(1)),
                },
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (vec![TargetSpec::any_target()], Effect::damage(2, 0)),
        ],
    )
}
