use crate::helpers::*;
use crate::ids::NANTUKO_VIGILANTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Nantuko Vigilante: Morph {1}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
// When this creature is turned face up, destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NANTUKO_VIGILANTE,
        "Nantuko Vigilante",
        "{3}{G}",
        &["Insect", "Druid", "Mutant"],
        3,
        2,
    )
    .with_ability(Ability::morph("{1}{G}"))
    .with_ability(when_turned_face_up(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::Destroy(Objects::Target(0)),
        "When this creature is turned face up, destroy target artifact or enchantment.",
    ))
}
