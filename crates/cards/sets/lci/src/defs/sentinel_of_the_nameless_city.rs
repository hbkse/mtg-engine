use crate::helpers::*;
use crate::ids::SENTINEL_OF_THE_NAMELESS_CITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Sentinel of the Nameless City: Vigilance
// Whenever this creature enters or attacks, create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENTINEL_OF_THE_NAMELESS_CITY,
        "Sentinel of the Nameless City",
        "{2}{G}",
        &["Merfolk", "Warrior", "Scout"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            create_maps(Amount::Fixed(1)),
        )
        .with_text("Whenever this creature enters or attacks, create a Map token."),
    )
}
