use crate::helpers::*;
use crate::ids::YOUR_TEMPLE_IS_UNDER_ATTACK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Your Temple Is Under Attack: Choose one —
// • Pray for Protection — Creatures you control gain indestructible until end of turn.
// • Strike a Deal — You and target opponent each draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        YOUR_TEMPLE_IS_UNDER_ATTACK,
        "Your Temple Is Under Attack",
        "{2}{W}",
    )
    .modal(vec![
        (
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Indestructible,
            ),
        ),
        (
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(2),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
            ]),
        ),
    ])
}
