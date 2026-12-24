use crate::helpers::*;
use crate::ids::PRIEST_OF_THE_BLESSED_GRAF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Priest of the Blessed Graf: At the beginning of your end step, create X 1/1 white Spirit creature tokens with flying, where X is the number of opponents who control more lands than you.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        PRIEST_OF_THE_BLESSED_GRAF,
        "Priest of the Blessed Graf",
        "{2}{W}",
        &["Human", "Cleric"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("voc", token_ids::SPIRIT_1_1_WHITE_FLYING),
                Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::Minus(
                            Box::new(count(lands().controlled_by_that_player())),
                            Box::new(count(lands().you_control())),
                        ),
                        n: 1,
                    }),
                },
            ),
        )
        .with_text("At the beginning of your end step, create X 1/1 white Spirit creature tokens with flying, where X is the number of opponents who control more lands than you."),
    )
}
