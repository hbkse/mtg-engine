use crate::ids::PESTERMITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pestermite: Flash
// Flying
// When this creature enters, you may tap or untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PESTERMITE,
        "Pestermite",
        "{2}{U}",
        &["Faerie", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::permanent()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("When this creature enters, you may tap or untap target permanent."),
    )
}
