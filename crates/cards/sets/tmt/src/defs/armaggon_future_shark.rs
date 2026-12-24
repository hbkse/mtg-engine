use crate::ids::ARMAGGON_FUTURE_SHARK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Armaggon, Future Shark: Flash
// When Armaggon enters, destroy up to three target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMAGGON_FUTURE_SHARK,
        "Armaggon, Future Shark",
        "{6}{B}{B}",
        &["Shark", "Horror", "Mutant"],
        9,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
            Effect::Destroy(Objects::EachTarget),
        )
        .with_text("When Armaggon enters, destroy up to three target creatures."),
    )
}
