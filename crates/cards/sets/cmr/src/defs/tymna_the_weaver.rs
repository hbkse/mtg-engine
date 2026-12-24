use crate::helpers::*;
use crate::ids::TYMNA_THE_WEAVER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::turn::Step;

// Tymna the Weaver: Lifelink
// At the beginning of each of your postcombat main phases, you may pay X life, where X is the number of opponents that were dealt combat damage this turn. If you do, draw X cards.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    let opponents_hit = || Amount::CountPlayers {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::happened_this_turn(
            EventFilter::player_dealt_damage(Who::Any, Some(true))
                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
        )),
    };
    CardDefinition::creature(
        TYMNA_THE_WEAVER,
        "Tymna the Weaver",
        "{1}{W}{B}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink, Keyword::Partner])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::PostcombatMain, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: opponents_hit(),
                },
                then: Some(Box::new(Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: opponents_hit(),
                })),
                otherwise: None,
            },
        )
        .with_text(
            "At the beginning of each of your postcombat main phases, you may pay X life, where X is the number of opponents that were dealt combat damage this turn. If you do, draw X cards.",
        ),
    )
}
