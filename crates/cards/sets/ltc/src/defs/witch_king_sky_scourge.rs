use crate::helpers::*;
use crate::ids::WITCH_KING_SKY_SCOURGE;
use mtg_engine_core::Name;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Witch-king, Sky Scourge: Flying
// Whenever you attack with one or more Wraiths, exile the top X cards of your library, where X is their total power. You may play those cards this turn.
// Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WITCH_KING_SKY_SCOURGE,
        "Witch-king, Sky Scourge",
        "{5}{B}{R}",
        &["Wraith", "Noble"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 603.2c: once for the attack, about the Wraiths declared.
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::permanent().you_control().subtype("Wraith")),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    // Rule 608.2h: each one's power now, or as it last existed.
                    count: Box::new(Amount::Aggregate {
                        over: Objects::Called(Name::GROUP),
                        what: Aggregate::TotalPowerAsLastExisted,
                    }),
                })
                .named("exiled"),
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
        .with_text("Whenever you attack with one or more Wraiths, exile the top X cards of your library, where X is their total power. You may play those cards this turn."),
    )
    .with_ability(Ability::undying())
}
