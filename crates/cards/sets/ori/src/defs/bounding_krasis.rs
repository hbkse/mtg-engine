use crate::ids::BOUNDING_KRASIS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bounding Krasis: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, you may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOUNDING_KRASIS,
        "Bounding Krasis",
        "{1}{G}{U}",
        &["Fish", "Lizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("When this creature enters, you may tap or untap target creature."),
    )
}
