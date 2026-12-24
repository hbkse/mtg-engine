use crate::ids::RATCATCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ratcatcher: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// At the beginning of your upkeep, you may search your library for a Rat card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RATCATCHER, "Ratcatcher", "{4}{B}{B}", &["Ogre", "Rogue"], 4, 4)
        .with_keywords(&[Keyword::Fear])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::card_in_library().subtype("Rat"),
                        1,
                        CardDestination::Hand,
                    )),
                },
            )
            .with_text("At the beginning of your upkeep, you may search your library for a Rat card, reveal it, put it into your hand, then shuffle."),
        )
}
