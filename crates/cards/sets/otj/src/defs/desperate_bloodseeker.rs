use crate::ids::DESPERATE_BLOODSEEKER;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Desperate Bloodseeker: Lifelink
// When this creature enters, target player mills two cards. (They put the top two cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESPERATE_BLOODSEEKER,
        "Desperate Bloodseeker",
        "{1}{B}",
        &["Vampire"],
        2,
        2,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text("When this creature enters, target player mills two cards."),
    )
}
