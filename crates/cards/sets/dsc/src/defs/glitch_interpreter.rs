use crate::helpers::*;
use crate::ids::GLITCH_INTERPRETER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Glitch Interpreter: When this creature enters, if you control no face-down permanents, return this creature to its owner's hand and manifest dread.
// Whenever one or more colorless creatures you control deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLITCH_INTERPRETER,
        "Glitch Interpreter",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if", checked again as it resolves.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent().face_down(true),
            ))),
            vec![],
            Effect::seq(vec![
                // Rule 400.7: only from the battlefield.
                Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self())),
                Effect::manifest_dread(),
            ]),
        )
        .with_text("When this creature enters, if you control no face-down permanents, return this creature to its owner's hand and manifest dread."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control().colorless()),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more colorless creatures you control deal combat damage to a player, draw a card."),
    )
}
