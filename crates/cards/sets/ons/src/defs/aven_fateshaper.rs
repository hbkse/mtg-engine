use crate::helpers::*;
use crate::ids::AVEN_FATESHAPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aven Fateshaper: Flying
// When this creature enters, look at the top four cards of your library, then put them back in any order.
// {4}{U}: Look at the top four cards of your library, then put them back in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_FATESHAPER,
        "Aven Fateshaper",
        "{6}{U}",
        &["Bird", "Wizard"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(rearrange_top(Amount::Fixed(4)))
            .with_text("When this creature enters, look at the top four cards of your library, then put them back in any order."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{U}")],
            vec![],
            rearrange_top(Amount::Fixed(4)),
        )
        .with_text("{4}{U}: Look at the top four cards of your library, then put them back in any order."),
    )
}
