use crate::ids::BRINE_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Brine Elemental: Morph {5}{U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, each opponent skips their next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRINE_ELEMENTAL,
        "Brine Elemental",
        "{4}{U}{U}",
        &["Elemental"],
        5,
        4,
    )
    .with_ability(Ability::morph("{5}{U}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![],
            Effect::SkipNextStep {
                player: PlayerRef::EachOpponent,
                step: Step::Untap,
            },
        )
        .with_text(
            "When this creature is turned face up, each opponent skips their next untap step.",
        ),
    )
}
