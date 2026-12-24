use crate::helpers::*;
use crate::ids::APHETTO_ALCHEMIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aphetto Alchemist: {T}: Untap target artifact or creature.
// Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APHETTO_ALCHEMIST,
        "Aphetto Alchemist",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap target artifact or creature."),
    )
    .with_ability(Ability::morph("{U}"))
}
