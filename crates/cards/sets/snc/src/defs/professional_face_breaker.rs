use crate::helpers::*;
use crate::ids::PROFESSIONAL_FACE_BREAKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayUntil};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Professional Face-Breaker: Menace
// Whenever one or more creatures you control deal combat damage to a player, create a Treasure token.
// Sacrifice a Treasure: Exile the top card of your library. You may play that card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROFESSIONAL_FACE_BREAKER,
        "Professional Face-Breaker",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control())
                    .by(Who::Any)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, create a Treasure token."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Treasure").you_control(),
            )],
            vec![],
            may_play_top(1, None, PlayUntil::EndOfTurn),
        )
        .with_text("Sacrifice a Treasure: Exile the top card of your library. You may play that card this turn."),
    )
}
