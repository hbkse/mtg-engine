use crate::helpers::*;
use crate::ids::MAD_AUNTIE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mad Auntie: Other Goblin creatures you control get +1/+1.
// {T}: Regenerate another target Goblin.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAD_AUNTIE,
        "Mad Auntie",
        "{2}{B}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        creatures_you_control().subtype("Goblin").other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            // Rule 109.2: any Goblin permanent other than this one.
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Goblin").other(),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{T}: Regenerate another target Goblin."),
    )
}
