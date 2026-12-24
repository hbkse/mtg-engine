use crate::helpers::*;
use crate::ids::KARAZIKAR_THE_EYE_TYRANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Karazikar, the Eye Tyrant: Whenever you attack a player, tap target creature that player controls and goad it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)
// Whenever an opponent attacks another one of your opponents, you and the attacking player each draw a card and lose 1 life.
pub fn card() -> CardDefinition {
    let draw_one = |player| Effect::DrawCards {
        player,
        count: Amount::Fixed(1),
    };
    CardDefinition::creature(
        KARAZIKAR_THE_EYE_TYRANT,
        "Karazikar, the Eye Tyrant",
        "{3}{B}{R}",
        &["Beholder"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        // Rule 508.3e: once for each player attacked.
        Ability::triggered(
            Trigger::AttacksPlayer {
                attacker: Who::You,
                defender: Who::Any,
            },
            vec![TargetSpec::object(
                ObjectFilter::creature().triggering_player_controls(),
            )],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::goad(Objects::Target(0)),
            ]),
        )
        .with_text("Whenever you attack a player, tap target creature that player controls and goad it. (Until your next turn, that creature attacks each combat if able and attacks a player other than you if able.)"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksPlayer {
                attacker: Who::Opponent,
                defender: Who::Opponent,
            },
            vec![],
            Effect::seq(vec![
                draw_one(PlayerRef::ActivePlayer),
                draw_one(PlayerRef::Controller),
                lose(1, PlayerRef::ActivePlayer),
                lose(1, PlayerRef::Controller),
            ]),
        )
        .with_text("Whenever an opponent attacks another one of your opponents, you and the attacking player each draw a card and lose 1 life."),
    )
}
