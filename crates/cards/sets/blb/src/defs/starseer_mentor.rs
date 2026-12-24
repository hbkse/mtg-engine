use crate::helpers::*;
use crate::ids::STARSEER_MENTOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Starseer Mentor: Flying, vigilance
// At the beginning of your end step, if you gained or lost life this turn, target opponent loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARSEER_MENTOR,
        "Starseer Mentor",
        "{3}{W}{B}",
        &["Bat", "Warlock"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Any(vec![
                gained_life_this_turn(),
                Condition::happened_this_turn(EventFilter::life_lost(Who::You)),
            ]),
            vec![TargetSpec::opponent()],
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: nonland_permanent(),
                    discard: ObjectFilter::card_in_hand(),
                },
                then: None,
                otherwise: Some(Box::new(lose(3, PlayerRef::Target(0)))),
            },
        )
        .with_text("At the beginning of your end step, if you gained or lost life this turn, target opponent loses 3 life unless they sacrifice a nonland permanent of their choice or discard a card."),
    )
}
