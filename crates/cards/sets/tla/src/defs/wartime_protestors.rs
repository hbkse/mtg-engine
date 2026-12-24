use crate::helpers::*;
use crate::ids::WARTIME_PROTESTORS;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wartime Protestors: Haste
// Whenever another Ally you control enters, put a +1/+1 counter on that creature and it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARTIME_PROTESTORS,
        "Wartime Protestors",
        "{3}{R}",
        &["Human", "Rebel", "Ally"],
        4,
        4,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(
            another_ally_enters(),
            vec![],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Triggering),
                Effect::gain_keyword(Objects::Triggering, Haste),
            ]),
        )
        .with_text("Whenever another Ally you control enters, put a +1/+1 counter on that creature and it gains haste until end of turn."),
    )
}
