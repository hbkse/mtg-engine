use crate::helpers::*;
use crate::ids::SPIDER_MAN_NOIR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Spider-Man Noir: Menace
// Whenever a creature you control attacks alone, put a +1/+1 counter on it. Then surveil X, where X is the number of counters on it. (Look at the top X cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_NOIR,
        "Spider-Man Noir",
        "{4}{B}",
        &["Spider", "Human", "Hero"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(ObjectFilter::creature().you_control()),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::Triggering),
                Effect::Surveil(Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::TotalCounters,
                }),
            ]),
        )
        .with_text("Whenever a creature you control attacks alone, put a +1/+1 counter on it. Then surveil X, where X is the number of counters on it."),
    )
}
