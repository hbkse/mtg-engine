use crate::helpers::*;
use crate::ids::MU_YANLING_WIND_RIDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Mu Yanling, Wind Rider: When Mu Yanling enters, create a 3/2 colorless Vehicle artifact token with crew 1.
// Vehicles you control have flying.
// Whenever one or more creatures you control with flying deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MU_YANLING_WIND_RIDER,
        "Mu Yanling, Wind Rider",
        "{2}{U}{U}",
        &["Human", "Wizard", "Pilot"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("dft", token_ids::VEHICLE), 1))
            .with_text("When Mu Yanling enters, create a 3/2 colorless Vehicle artifact token with crew 1."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Vehicle").you_control(),
        Keyword::Flying,
    ))
    .with_ability(
        // Rule 603.2c: once per combat damage step for each player dealt
        // damage ("one or more").
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(
                        ObjectFilter::creature()
                            .with(Predicate::Keyword(Keyword::Flying))
                            .you_control(),
                    )
                    .with(EventPredicate::Combat(true))
                    .by(Who::Any),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more creatures you control with flying deal combat damage to a player, draw a card."),
    )
}
