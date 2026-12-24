use crate::helpers::*;
use crate::ids::POETIC_INGENUITY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Poetic Ingenuity: Whenever one or more Dinosaurs you control attack, create that many Treasure tokens.
// Whenever you cast an artifact spell, create a 3/1 red Dinosaur creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(POETIC_INGENUITY, "Poetic Ingenuity", "{2}{R}")
        .with_ability(
            // Rule 603.2c: the group of attackers, "that many".
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked)
                        .object(ObjectFilter::permanent().subtype("Dinosaur").you_control()),
                ),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("lci", token_ids::TREASURE),
                    Amount::EventAmount,
                ),
            )
            .with_text("Whenever one or more Dinosaurs you control attack, create that many Treasure tokens."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![],
                Effect::create_tokens(token("lci", token_ids::DINOSAUR_3_1_RED), 1),
            )
            .triggers_only_once_each_turn()
            .with_text("Whenever you cast an artifact spell, create a 3/1 red Dinosaur creature token. This ability triggers only once each turn."),
        )
}
