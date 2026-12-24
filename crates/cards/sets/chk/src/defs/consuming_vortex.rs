use crate::ids::CONSUMING_VORTEX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Consuming Vortex: Return target creature to its owner's hand.
// Splice onto Arcane {3}{U}
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSUMING_VORTEX, "Consuming Vortex", "{1}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_ability(Ability::splice_onto_arcane("{3}{U}"))
}
