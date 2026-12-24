use crate::helpers::*;
use crate::ids::PERFORATING_ARTIST;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};

// Perforating Artist: Deathtouch. Raid — At the beginning of your end step, if you attacked this turn, each opponent loses 3 life unless that player sacrifices a nonland permanent of their choice or discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PERFORATING_ARTIST,
        "Perforating Artist",
        "{1}{B}{R}",
        &["Devil"],
        3,
        2,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(Ability::triggered_if(
        Trigger::your_end_step(),
        Condition::you_attacked_this_turn(),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::EachOpponent,
            cost: ResolutionCost::Sacrifice {
                filter: nonland_permanent(),
            },
            then: None,
            otherwise: Some(Box::new(Effect::PayOrElse {
                payer: PlayerRef::EachOpponent,
                cost: ResolutionCost::Discard { count: 1 },
                then: None,
                otherwise: Some(Box::new(lose(3, PlayerRef::EachOpponent))),
            })),
        },
    ).with_text("Raid — At the beginning of your end step, if you attacked this turn, each opponent loses 3 life unless that player sacrifices a nonland permanent of their choice or discards a card."))
}
