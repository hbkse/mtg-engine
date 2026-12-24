use crate::helpers::*;
use crate::ids::MIRKWOOD_BATS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Mirkwood Bats: Flying
// Whenever you create or sacrifice a token, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRKWOOD_BATS, "Mirkwood Bats", "{3}{B}", &["Bat"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    // Rule 111.2: whoever creates a token owns it.
                    Trigger::enters(ObjectFilter::permanent().token(true).you_own()),
                    Trigger::On(
                        EventFilter::new(EventKind::Sacrificed)
                            .by(Who::You)
                            .object(ObjectFilter::permanent().token(true)),
                    ),
                ]),
                vec![],
                lose(1, PlayerRef::EachOpponent),
            )
            .with_text("Whenever you create or sacrifice a token, each opponent loses 1 life."),
        )
}
