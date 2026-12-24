use crate::helpers::*;
use crate::ids::EVEN_THE_SCORE;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;

// Even the Score: This spell costs {U}{U}{U} less to cast if an opponent has drawn four or more cards this turn.
// Draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EVEN_THE_SCORE, "Even the Score", "{X}{U}{U}{U}")
        .with_ability(Ability::CostsLessMana {
            mana: cost("{U}{U}{U}"),
            times: Amount::IfElse {
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::count_this_turn(EventFilter::drew(Who::Opponent)),
                    n: 4,
                }),
                then: Box::new(Amount::Fixed(1)),
                otherwise: Box::new(Amount::Fixed(0)),
            },
        })
        .spell(
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        )
}
