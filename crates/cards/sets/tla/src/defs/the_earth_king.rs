use crate::helpers::*;
use crate::ids::THE_EARTH_KING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// The Earth King: When The Earth King enters, create a 4/4 green Bear creature token.
// Whenever one or more creatures you control with power 4 or greater attack, search your library for up to that many basic land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_EARTH_KING,
        "The Earth King",
        "{3}{G}",
        &["Human", "Noble", "Ally"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("tla", token_ids::BEAR_4_4_GREEN), 1))
            .with_text("When The Earth King enters, create a 4/4 green Bear creature token."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the attack; "that many" is the number
            // of such creatures that attacked.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked)
                    .object(ObjectFilter::creature().you_control().min_power(4)),
            ),
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::EventAmount,
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
        )
        .with_text("Whenever one or more creatures you control with power 4 or greater attack, search your library for up to that many basic land cards, put them onto the battlefield tapped, then shuffle."),
    )
}
