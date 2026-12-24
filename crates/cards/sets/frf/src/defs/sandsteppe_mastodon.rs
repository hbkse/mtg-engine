use crate::ids::SANDSTEPPE_MASTODON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sandsteppe Mastodon: Reach
// When this creature enters, bolster 5. (Choose a creature with the least toughness among creatures you control and put five +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSTEPPE_MASTODON,
        "Sandsteppe Mastodon",
        "{5}{G}{G}",
        &["Elephant"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::bolster(Amount::Fixed(5)),
        )
        .with_text("When this creature enters, bolster 5."),
    )
}
