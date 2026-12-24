use crate::helpers::*;
use crate::ids::REGAL_LEOSAUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Regal Leosaur: Mutate {1}{R/W}{R/W} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Whenever this creature mutates, other creatures you control get +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REGAL_LEOSAUR,
        "Regal Leosaur",
        "{R}{W}",
        &["Dinosaur", "Cat"],
        2,
        2,
    )
    .mutate("{1}{R/W}{R/W}")
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            Effect::pump(Objects::Matching(creatures_you_control().other()), 2, 1),
        )
        .with_text("Whenever this creature mutates, other creatures you control get +2/+1 until end of turn."),
    )
}
