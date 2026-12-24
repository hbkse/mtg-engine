use crate::helpers::*;
use crate::ids::DUST_STALKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Dust Stalker: Devoid (This card has no color.)
// Haste
// At the beginning of each end step, if you control no other colorless creatures, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUST_STALKER, "Dust Stalker", "{2}{B}{R}", &["Eldrazi"], 5, 3)
        .devoid()
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            // Rule 603.4: an intervening "if", checked as it triggers and as
            // it resolves.
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::Not(Box::new(you_control_one(
                    creatures_you_control().colorless().other(),
                ))),
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("At the beginning of each end step, if you control no other colorless creatures, return this creature to its owner's hand."),
        )
}
