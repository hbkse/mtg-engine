use crate::helpers::*;
use crate::ids::FAERIE_VANDAL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Faerie Vandal: Flash
// Flying
// Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_VANDAL,
        "Faerie Vandal",
        "{1}{U}",
        &["Faerie", "Rogue"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text(
            "Whenever you draw your second card each turn, put a +1/+1 counter on this creature.",
        ),
    )
}
