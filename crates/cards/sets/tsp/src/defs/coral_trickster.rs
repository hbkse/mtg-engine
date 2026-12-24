use crate::ids::CORAL_TRICKSTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coral Trickster: Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, you may tap or untap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORAL_TRICKSTER,
        "Coral Trickster",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::morph("{U}"))
    .with_ability(
        // A required target; tapping or untapping (or neither) is chosen as
        // it resolves.
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("When this creature is turned face up, you may tap or untap target permanent."),
    )
}
