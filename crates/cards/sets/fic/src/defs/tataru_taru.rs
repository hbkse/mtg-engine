use crate::helpers::*;
use crate::ids::TATARU_TARU;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Tataru Taru: When Tataru Taru enters, you draw a card and target opponent may draw a card.
// Scions' Secretary — Whenever an opponent draws a card, if it isn't that player's turn, create a tapped Treasure token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TATARU_TARU,
        "Tataru Taru",
        "{1}{W}",
        &["Dwarf", "Advisor"],
        0,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(1),
                // Rule 608.2d: the targeted opponent chooses.
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(1),
                        }),
                    }),
                },
            ]),
        )
        .with_text("When Tataru Taru enters, you draw a card and target opponent may draw a card."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::draws(Who::Opponent, None),
            Condition::Not(Box::new(Condition::SamePlayer(
                PlayerRef::Triggering,
                PlayerRef::ActivePlayer,
            ))),
            vec![],
            Effect::create_tokens(token("fic", token_ids::TREASURE), 1).tapped(),
        )
        .triggers_only_once_each_turn()
        .with_text("Scions' Secretary — Whenever an opponent draws a card, if it isn't that player's turn, create a tapped Treasure token. This ability triggers only once each turn."),
    )
}
