use crate::helpers::*;
use crate::ids::VAAN_STREET_THIEF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Vaan, Street Thief: Whenever one or more Scouts, Pirates, and/or Rogues you control deal combat damage to a player, exile the top card of that player's library. You may cast it. If you don't, create a Treasure token.
// Whenever you cast a spell you don't own, put a +1/+1 counter on each Scout, Pirate, and Rogue you control.
pub fn card() -> CardDefinition {
    // "Each Scout, Pirate, and Rogue you control": permanents with those
    // subtypes (a Kindred one too, rule 308); only creatures deal combat
    // damage, so the same filter serves the first ability.
    let party = || {
        ObjectFilter::permanent()
            .you_control()
            .subtype("Scout")
            .subtype("Pirate")
            .subtype("Rogue")
    };
    CardDefinition::creature(
        VAAN_STREET_THIEF,
        "Vaan, Street Thief",
        "{2}{R}",
        &["Human", "Scout"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(party())
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::CastIfAble {
less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    spell_max_mana_value: None,
                    spells: None,
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                    free: false,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
                Effect::when(
                    Condition::Not(Box::new(Condition::Happened {
                        event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                        window: Window::ThisResolution,
                    })),
                    Effect::create_tokens(token("fin", token_ids::TREASURE), 1),
                ),
            ]),
        )
        .with_text("Whenever one or more Scouts, Pirates, and/or Rogues you control deal combat damage to a player, exile the top card of that player's library. You may cast it. If you don't, create a Treasure token."),
    )
    .with_ability(
        Ability::triggered(
            // Two-player exactness: a spell you don't own is one an
            // opponent owns.
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().owned_by(ControllerFilter::Opponent),
            ),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(party()),
                counter: mtg_engine_core::object::CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever you cast a spell you don't own, put a +1/+1 counter on each Scout, Pirate, and Rogue you control."),
    )
}
