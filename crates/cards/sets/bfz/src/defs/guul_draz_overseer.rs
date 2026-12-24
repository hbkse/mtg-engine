use crate::helpers::*;
use crate::ids::GUUL_DRAZ_OVERSEER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Guul Draz Overseer: Flying
// Landfall — Whenever a land you control enters, other creatures you control get +1/+0 until end of turn. If that land is a Swamp, those creatures get +2/+0 until end of turn instead.
pub fn card() -> CardDefinition {
    let others = || Objects::Matching(creatures_you_control().other());
    let pump = |n| Effect::Pump {
        what: others(),
        power: Amount::Fixed(n),
        toughness: Amount::Fixed(0),
    };
    CardDefinition::creature(
        GUUL_DRAZ_OVERSEER,
        "Guul Draz Overseer",
        "{4}{B}{B}",
        &["Vampire"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::if_else(
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::permanent().subtype("Swamp"),
                },
                pump(2),
                pump(1),
            ),
        )
        .with_text("Landfall — Whenever a land you control enters, other creatures you control get +1/+0 until end of turn. If that land is a Swamp, those creatures get +2/+0 until end of turn instead."),
    )
}
