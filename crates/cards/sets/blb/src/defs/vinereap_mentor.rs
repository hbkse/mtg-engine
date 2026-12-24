use crate::helpers::*;
use crate::ids::VINEREAP_MENTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;

// Vinereap Mentor: When this creature enters or dies, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VINEREAP_MENTOR,
        "Vinereap Mentor",
        "{B}{G}",
        &["Squirrel", "Druid"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            create_food(),
        )
        .with_text("When this creature enters or dies, create a Food token."),
    )
}
