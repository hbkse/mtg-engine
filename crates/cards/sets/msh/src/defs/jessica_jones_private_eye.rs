use crate::helpers::*;
use crate::ids::JESSICA_JONES_PRIVATE_EYE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef, Quantity};

// Jessica Jones, Private Eye: {T}, Put a stun counter on Jessica Jones: Exile the top X cards of your library, where X is Jessica Jones's power. You may play those cards this turn. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JESSICA_JONES_PRIVATE_EYE,
        "Jessica Jones, Private Eye",
        "{2}{R}",
        &["Human", "Detective", "Hero"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::PutCounter {
                    counter: stun(),
                    count: 1,
                },
            ],
            vec![],
            Effect::seq(vec![
                Effect::Exile {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                    },
                    until_source_leaves: false,
                }.named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("{T}, Put a stun counter on Jessica Jones: Exile the top X cards of your library, where X is Jessica Jones's power. You may play those cards this turn."),
    )
}
