use crate::helpers::*;
use crate::ids::DAMIA_SAGE_OF_STONE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Damia, Sage of Stone: Deathtouch
// Skip your draw step.
// At the beginning of your upkeep, if you have fewer than seven cards in hand, draw cards equal to the difference.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAMIA_SAGE_OF_STONE, "Damia, Sage of Stone", "{4}{B}{G}{U}", &["Gorgon", "Wizard"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(Ability::Static(StaticAbility::SkipStep {
            who: Who::You,
            step: Step::Draw,
        }))
        .with_ability(
            // Rule 603.4: checked again on resolution.
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::Not(Box::new(cards_in_hand_at_least(7))),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Minus(
                        Box::new(Amount::Fixed(7)),
                        Box::new(cards_in_your_hand()),
                    ),
                },
            )
            .with_text("At the beginning of your upkeep, if you have fewer than seven cards in hand, draw cards equal to the difference."),
        )
}
