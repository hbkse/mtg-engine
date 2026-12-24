use crate::helpers::*;
use crate::ids::FAERIE_NOBLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Faerie Noble: Flying
// Other Faerie creatures you control get +0/+1.
// {T}: Other Faerie creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    let others = || creatures_you_control().subtype("Faerie").other();
    CardDefinition::creature(
        FAERIE_NOBLE,
        "Faerie Noble",
        "{2}{G}",
        &["Faerie", "Noble"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(others(), 0, 1))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::pump(Objects::Matching(others()), 1, 0),
        )
        .with_text("{T}: Other Faerie creatures you control get +1/+0 until end of turn."),
    )
}
