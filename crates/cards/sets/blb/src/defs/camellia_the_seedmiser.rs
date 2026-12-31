use crate::helpers::*;
use crate::ids::CAMELLIA_THE_SEEDMISER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Camellia, the Seedmiser: Menace
// Other Squirrels you control have menace.
// Whenever you sacrifice one or more Foods, create a 1/1 green Squirrel creature token.
// {2}, Forage: Put a +1/+1 counter on each other Squirrel you control. (To forage, exile three cards from your graveyard or sacrifice a Food.)
pub fn card() -> CardDefinition {
    let other_squirrels = || {
        ObjectFilter::permanent()
            .subtype("Squirrel")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        CAMELLIA_THE_SEEDMISER,
        "Camellia, the Seedmiser",
        "{1}{B}{G}",
        &["Squirrel", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::grant(other_squirrels(), Keyword::Menace))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Sacrificed)
                    .object(ObjectFilter::permanent().subtype("Food"))
                    .by(Who::You),
            ),
            vec![],
            Effect::create_tokens(token("blb", token_ids::SQUIRREL), 1),
        )
        .with_text(
            "Whenever you sacrifice one or more Foods, create a 1/1 green Squirrel creature token.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Forage],
            vec![],
            plus_one_counter_on(Objects::Matching(other_squirrels())),
        )
        .with_text("{2}, Forage: Put a +1/+1 counter on each other Squirrel you control."),
    )
}
