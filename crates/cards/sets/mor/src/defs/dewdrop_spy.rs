use crate::ids::DEWDROP_SPY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dewdrop Spy: Flash
// Flying
// When this creature enters, look at the top card of target player's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEWDROP_SPY,
        "Dewdrop Spy",
        "{1}{U}{U}",
        &["Faerie", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::LookAt {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(1)),
                },
                player: PlayerRef::Controller,
            },
        )
        .with_text("When this creature enters, look at the top card of target player's library."),
    )
}
