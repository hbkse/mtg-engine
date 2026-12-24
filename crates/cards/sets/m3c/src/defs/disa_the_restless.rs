use crate::helpers::*;
use crate::ids::{DISA_THE_RESTLESS, TARMOGOYF};
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::FilterZone;

// Disa the Restless: Whenever a Lhurgoyf permanent card is put into your graveyard from anywhere other than the battlefield, put it onto the battlefield.
// Whenever one or more creatures you control deal combat damage to a player, create a Tarmogoyf token.
// Rule 111.11: Tarmogoyf isn't a predefined token, so the token has the
// characteristics of the Tarmogoyf card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISA_THE_RESTLESS,
        "Disa the Restless",
        "{2}{B}{R}{G}",
        &["Human", "Scout"],
        5,
        6,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .to(FilterZone::Graveyard)
                    .with(EventPredicate::Not(Box::new(EventPredicate::From(
                        FilterZone::Battlefield,
                    ))))
                    .object(
                        permanent_card(FilterZone::Graveyard)
                            .subtype("Lhurgoyf")
                            .token(false)
                            .you_own(),
                    ),
            ),
            vec![],
            Effect::put_onto_battlefield(Objects::Triggering),
        )
        .with_text("Whenever a Lhurgoyf permanent card is put into your graveyard from anywhere other than the battlefield, put it onto the battlefield."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control())
                    .by(Who::Any)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::CreateNamedToken {
                player: PlayerRef::Controller,
                card: TARMOGOYF,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever one or more creatures you control deal combat damage to a player, create a Tarmogoyf token."),
    )
}
