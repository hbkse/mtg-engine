use crate::ids::CACTUAR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cactuar: Trample
// At the beginning of your end step, if this creature didn't enter the battlefield this turn, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CACTUAR, "Cactuar", "{G}", &["Plant"], 3, 3)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().entered_zone_this_turn(),
                })),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("At the beginning of your end step, if this creature didn't enter the battlefield this turn, return it to its owner's hand."),
        )
}
