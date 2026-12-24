use crate::helpers::*;
use crate::ids::MILES_TAILS_PROWER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Miles "Tails" Prower: Flash
// Flying
// Whenever a Vehicle you control enters, draw a card if it has flying. Otherwise, put a flying counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MILES_TAILS_PROWER, "Miles \"Tails\" Prower", "{1}{W}{U}", &["Fox", "Artificer"], 3, 1)
        .legendary()
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().subtype("Vehicle").you_control()),
                vec![],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::permanent().with_keyword(Keyword::Flying),
                    },
                    Effect::draw(1),
                    // Rule 122.1b.
                    put_counters(Objects::Triggering, named("flying"), 1),
                ),
            )
            .with_text("Whenever a Vehicle you control enters, draw a card if it has flying. Otherwise, put a flying counter on it."),
        )
}
