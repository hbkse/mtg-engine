use crate::ids::RULES_OF_ACQUISITION;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rules of Acquisition: Choose one —
// • Follow the 3rd Rule — Gain control of target nonland permanent an opponent controls. That opponent draws three cards.
// • Follow the 98th Rule — Target opponent gains control of target nonland permanent you control. If they do, you draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RULES_OF_ACQUISITION, "Rules of Acquisition", "{3}{U}{U}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .not_type(mtg_engine_core::card::CardType::Land)
                    .opponent_controls(),
            )],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                // Two players: "that opponent" (the permanent's former
                // controller) is the opponent; the target's controller is
                // already you by now.
                Effect::DrawCards {
                    player: PlayerRef::EachOpponent,
                    count: Amount::Fixed(3),
                },
            ]),
        ),
        (
            vec![
                TargetSpec::opponent(),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .not_type(mtg_engine_core::card::CardType::Land)
                        .you_control(),
                ),
            ],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(1),
                    player: PlayerRef::Target(0),
                    until_end_of_turn: false,
                },
                // "If they do": control actually changed (613.1b).
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::gains_control(Who::Opponent, Who::You),
                        window: Window::ThisResolution,
                    },
                    Effect::draw(3),
                ),
            ]),
        ),
    ])
}
