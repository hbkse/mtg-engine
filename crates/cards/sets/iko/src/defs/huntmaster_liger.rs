use crate::helpers::*;
use crate::ids::HUNTMASTER_LIGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Huntmaster Liger: Mutate {2}{W} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, other creatures you control get +X/+X until end of turn, where X is the number of times this creature has mutated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNTMASTER_LIGER,
        "Huntmaster Liger",
        "{3}{W}",
        &["Cat"],
        3,
        4,
    )
    .mutate("{2}{W}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().other()),
                power: Amount::times_this_mutated(),
                toughness: Amount::times_this_mutated(),
            },
        )
        .with_text("Whenever this creature mutates, other creatures you control get +X/+X until end of turn, where X is the number of times this creature has mutated."),
    )
}
