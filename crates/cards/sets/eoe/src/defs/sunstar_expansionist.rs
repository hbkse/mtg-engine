use crate::helpers::*;
use crate::ids::SUNSTAR_EXPANSIONIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sunstar Expansionist: When this creature enters, if an opponent controls more lands than you, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// Landfall — Whenever a land you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    let lands = ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        SUNSTAR_EXPANSIONIST,
        "Sunstar Expansionist",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::ForAnyPlayer {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(lands.clone().controlled_by_that_player())),
                        Box::new(count(lands.you_control())),
                    ),
                    n: 1,
                }),
            },
            vec![],
            Effect::create_tokens(token("eoe", token_ids::LANDER), 1),
        )
        .with_text("When this creature enters, if an opponent controls more lands than you, create a Lander token."),
    )
    .with_ability(
        Ability::triggered(landfall(), vec![], Effect::pump_self(1, 0))
            .with_text("Landfall — Whenever a land you control enters, this creature gets +1/+0 until end of turn."),
    )
}
