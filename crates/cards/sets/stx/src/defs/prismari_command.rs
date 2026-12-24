use crate::helpers::*;
use crate::ids::PRISMARI_COMMAND;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prismari Command: Choose two —
// • Prismari Command deals 2 damage to any target.
// • Target player draws two cards, then discards two cards.
// • Target player creates a Treasure token.
// • Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PRISMARI_COMMAND, "Prismari Command", "{1}{U}{R}").modal_choose(
        2,
        false,
        vec![
            (vec![TargetSpec::any_target()], Effect::damage(2, 0)),
            (
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(2),
                    },
                    Effect::Discard {
                        player: PlayerRef::Target(0),
                        count: Some(Amount::Fixed(2)),
                    },
                ]),
            ),
            (
                vec![TargetSpec::player()],
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    token("stx", token_ids::TREASURE),
                    Amount::Fixed(1),
                ),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
        ],
    )
}
