use crate::helpers::*;
use crate::ids::BIRTH_OF_THE_IMPERIUM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Birth of the Imperium: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 2/2 white Astartes Warrior creature token with vigilance for each opponent you have.
// II — Each opponent sacrifices a creature of their choice.
// III — Draw two cards for each opponent who controls fewer creatures than you.
pub fn card() -> CardDefinition {
    let creatures_of_that_player = || count(ObjectFilter::creature().controlled_by_that_player());
    CardDefinition::saga(BIRTH_OF_THE_IMPERIUM, "Birth of the Imperium", "{2}{W}{U}{B}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("40k", token_ids::ASTARTES_WARRIOR_2_2_WHITE),
                    Amount::CountPlayers { players: PlayerRef::EachOpponent, condition: Box::new(Condition::All(vec![])) },
                ),
            )
            .with_text("I — Create a 2/2 white Astartes Warrior creature token with vigilance for each opponent you have."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::PlayerSacrifices { player: PlayerRef::EachOpponent, filter: ObjectFilter::creature(), count: Amount::Fixed(1) },
            )
            .with_text("II — Each opponent sacrifices a creature of their choice."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Scaled(
                        Box::new(Amount::CountPlayers {
                            players: PlayerRef::EachOpponent,
                            condition: Box::new(Condition::AmountAtLeast {
                                amount: Amount::Minus(Box::new(count(creatures_you_control())), Box::new(creatures_of_that_player())),
                                n: 1,
                            }),
                        }),
                        2,
                    ),
                },
            )
            .with_text("III — Draw two cards for each opponent who controls fewer creatures than you."),
        )
}
