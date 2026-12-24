use crate::ids::VORACIOUS_TOME_SKIMMER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Voracious Tome-Skimmer: Flying
// Whenever you cast a spell during an opponent's turn, you may pay 1 life. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORACIOUS_TOME_SKIMMER,
        "Voracious Tome-Skimmer",
        "{U/B}{U/B}{U/B}",
        &["Faerie", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::casts(Who::You, ObjectFilter::spell())),
                condition: Condition::Not(Box::new(Condition::YourTurn)),
            },
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: Amount::Fixed(1),
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a spell during an opponent's turn, you may pay 1 life. If you do, draw a card."),
    )
}
