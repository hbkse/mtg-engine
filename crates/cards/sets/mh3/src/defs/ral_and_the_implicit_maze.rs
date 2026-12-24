use crate::helpers::*;
use crate::ids::{RAL_AND_THE_IMPLICIT_MAZE, SPELLGORGER_WEIRD};
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayUntil, PlayerRef, ResolutionCost,
};

// Ral and the Implicit Maze: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — This Saga deals 2 damage to each creature and planeswalker your opponents control.
// II — You may discard a card. If you do, exile the top two cards of your library. You may play them until the end of your next turn.
// III — Create a Spellgorger Weird token. (It's a {2}{R} 2/2 Weird creature with "Whenever you cast a noncreature spell, put a +1/+1 counter on Spellgorger Weird.")
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        RAL_AND_THE_IMPLICIT_MAZE,
        "Ral and the Implicit Maze",
        "{3}{R}{R}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(creature_or_planeswalker().opponent_controls()),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("I — This Saga deals 2 damage to each creature and planeswalker your opponents control."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(may_play_top(
                    2,
                    None,
                    PlayUntil::EndOfYourNextTurn,
                ))),
                otherwise: None,
            },
        )
        .with_text("II — You may discard a card. If you do, exile the top two cards of your library. You may play them until the end of your next turn."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            // Rule 111.11: the token is a copy of the Spellgorger Weird card.
            Effect::CreateNamedToken {
                player: PlayerRef::Controller,
                card: SPELLGORGER_WEIRD,
                count: Amount::Fixed(1),
            },
        )
        .with_text("III — Create a Spellgorger Weird token."),
    )
}
