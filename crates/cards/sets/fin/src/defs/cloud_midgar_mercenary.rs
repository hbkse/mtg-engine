use crate::helpers::*;
use crate::ids::CLOUD_MIDGAR_MERCENARY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cloud, Midgar Mercenary: When Cloud enters, search your library for an Equipment card, reveal it, put it into your hand, then shuffle.
// As long as Cloud is equipped, if a triggered ability of Cloud or an Equipment attached to it triggers, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUD_MIDGAR_MERCENARY,
        "Cloud, Midgar Mercenary",
        "{W}{W}",
        &["Human", "Soldier", "Mercenary"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::search_library(ObjectFilter::card_in_library().subtype("Equipment"), 1, CardDestination::Hand))
        .with_text("When Cloud enters, search your library for an Equipment card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().equipped(true),
        },
        // Rule 603.2d, judged as the ability triggers.
        StaticAbility::TriggersAdditionalTime {
            sources: ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent()
                    .subtype("Equipment")
                    .attached_to_this(),
            ]),
            cause: None,
        },
    ))
}
