use crate::helpers::*;
use crate::ids::MARKOV_PURIFIER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Markov Purifier: Lifelink
// At the beginning of your end step, if you gained life this turn, you may pay {2}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARKOV_PURIFIER,
        "Markov Purifier",
        "{1}{W}{B}",
        &["Vampire", "Cleric"],
        2,
        3,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            gained_life_this_turn(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, if you gained life this turn, you may pay {2}. If you do, draw a card."),
    )
}
