use crate::helpers::*;
use crate::ids::PACIFICATION_ARRAY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pacification Array: {2}, {T}: Tap target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PACIFICATION_ARRAY, "Pacification Array", "{1}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(artifact_or_creature())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}, {T}: Tap target artifact or creature."),
    )
}
