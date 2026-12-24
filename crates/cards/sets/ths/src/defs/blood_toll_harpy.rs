use crate::ids::BLOOD_TOLL_HARPY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Blood-Toll Harpy: Flying
// When this creature enters, each player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_TOLL_HARPY,
        "Blood-Toll Harpy",
        "{2}{B}",
        &["Harpy"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::LoseLife {
            player: PlayerRef::EachPlayer,
            amount: Amount::Fixed(1),
        })
        .with_text("When this creature enters, each player loses 1 life."),
    )
}
