use crate::ids::VIASHINO_BLADESCOUT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Viashino Bladescout: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_BLADESCOUT,
        "Viashino Bladescout",
        "{1}{R}{R}",
        &["Lizard", "Scout"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text(
            "When this creature enters, target creature gains first strike until end of turn.",
        ),
    )
}
