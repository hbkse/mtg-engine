use crate::helpers::*;
use crate::ids::URABRASK_HERETIC_PRAETOR;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil, PlayerRef};
use mtg_engine_core::turn::Step;

// Urabrask, Heretic Praetor: Haste
// At the beginning of your upkeep, exile the top card of your library. You may play it this turn.
// At the beginning of each opponent's upkeep, the next time they would draw a card this turn, instead they exile the top card of their library. They may play it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URABRASK_HERETIC_PRAETOR,
        "Urabrask, Heretic Praetor",
        "{3}{R}{R}",
        &["Phyrexian", "Praetor"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("At the beginning of your upkeep, exile the top card of your library. You may play it this turn."),
    )
    .with_ability(
        // "they" is that player, and "you" in the granted replacement is them
        // (113.1b).
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Opponent),
            vec![],
            Effect::grant_player_abilities_to(
                PlayerRef::Triggering,
                vec![Ability::Static(StaticAbility::Replace {
                    event: ProposedEvent::Draw {
                        who: Who::You,
                        condition: None,
                        already_drawn: 0,
                    },
                    instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(
                        may_play_top(1, None, PlayUntil::EndOfTurn),
                    )))),
                })],
            ),
        )
        .with_text("At the beginning of each opponent's upkeep, the next time they would draw a card this turn, instead they exile the top card of their library. They may play it this turn."),
    )
}
