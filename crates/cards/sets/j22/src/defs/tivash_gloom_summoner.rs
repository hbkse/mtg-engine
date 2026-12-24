use crate::helpers::*;
use crate::ids::TIVASH_GLOOM_SUMMONER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Tivash, Gloom Summoner: Lifelink
// At the beginning of your end step, if you gained life this turn, you may pay X life, where X is the amount of life you gained this turn. If you do, create an X/X black Demon creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIVASH_GLOOM_SUMMONER,
        "Tivash, Gloom Summoner",
        "{4}{B}",
        &["Human", "Warlock"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            gained_life_this_turn(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: Amount::life_gained_this_turn(),
                },
                then: Some(Box::new(Effect::sized_tokens(
                    token("c21", token_ids::DEMON_X_X_BLACK),
                    Amount::Fixed(1),
                    Amount::life_gained_this_turn(),
                ))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, if you gained life this turn, you may pay X life, where X is the amount of life you gained this turn. If you do, create an X/X black Demon creature token with flying."),
    )
}
