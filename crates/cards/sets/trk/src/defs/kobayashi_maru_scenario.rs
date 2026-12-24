use crate::helpers::*;
use crate::ids::KOBAYASHI_MARU_SCENARIO;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kobayashi Maru Scenario: At the beginning of your upkeep, choose one that hasn't been chosen —
// • Hail — Return up to one target creature an opponent controls with mana value 3 or less to its owner's hand.
// • Sensors — Draw two cards.
// • Transport — Create two 1/1 red Officer creature tokens.
// • Abandon Ship — You lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        KOBAYASHI_MARU_SCENARIO,
        "Kobayashi Maru Scenario",
        "{1}{U}{U}",
    )
    .with_ability(
        Ability::triggered_modal(
            mtg_engine_core::ability::Trigger::your_upkeep(),
            None,
            vec![
                (
                    vec![
                        TargetSpec::object(
                            ObjectFilter::creature()
                                .opponent_controls()
                                .max_mana_value(3),
                        )
                        .optional(),
                    ],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (vec![], Effect::draw(2)),
                (
                    vec![],
                    Effect::create_tokens(token("trk", token_ids::OFFICER), 2),
                ),
                (
                    vec![],
                    Effect::LoseGame {
                        player: PlayerRef::Controller,
                    },
                ),
            ],
            true,
        )
        .with_text("At the beginning of your upkeep, choose one that hasn't been chosen —"),
    )
}
