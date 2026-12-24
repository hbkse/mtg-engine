use crate::helpers::*;
use crate::ids::LINVALA_THE_PRESERVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Linvala, the Preserver: Flying
// When Linvala enters, if an opponent has more life than you, you gain 5 life.
// When Linvala enters, if an opponent controls more creatures than you, create a 3/3 white Angel creature token with flying.
pub fn card() -> CardDefinition {
    // "If an opponent has more [amount] than you."
    let opponent_has_more = |theirs: Amount, yours: Amount| Condition::ForAnyPlayer {
        players: PlayerRef::EachOpponent,
        condition: Box::new(Condition::AmountAtLeast {
            amount: Amount::Minus(Box::new(theirs), Box::new(yours)),
            n: 1,
        }),
    };
    CardDefinition::creature(
        LINVALA_THE_PRESERVER,
        "Linvala, the Preserver",
        "{4}{W}{W}",
        &["Angel"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            opponent_has_more(
                Amount::LifeOf(PlayerRef::ThatPlayer),
                Amount::LifeOf(PlayerRef::Controller),
            ),
            vec![],
            Effect::gain_life(5),
        )
        .with_text("When Linvala enters, if an opponent has more life than you, you gain 5 life."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            opponent_has_more(
                count(ObjectFilter::creature().controlled_by_that_player()),
                count(creatures_you_control()),
            ),
            vec![],
            Effect::create_tokens(token("ogw", token_ids::ANGEL_3_3_WHITE_FLYING), 1),
        )
        .with_text("When Linvala enters, if an opponent controls more creatures than you, create a 3/3 white Angel creature token with flying."),
    )
}
