use crate::ids::WALL_OF_LOST_THOUGHTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Wall of Lost Thoughts: Defender (This creature can't attack.)
// When this creature enters, target player mills four cards. (They put the top four cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_LOST_THOUGHTS,
        "Wall of Lost Thoughts",
        "{1}{U}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
        .with_text("When this creature enters, target player mills four cards."),
    )
}
