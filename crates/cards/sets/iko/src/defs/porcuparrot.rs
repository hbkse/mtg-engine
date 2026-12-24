use crate::ids::PORCUPARROT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Porcuparrot: Mutate {2}{R} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// {T}: This creature deals X damage to any target, where X is the number of times this creature has mutated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PORCUPARROT,
        "Porcuparrot",
        "{3}{R}",
        &["Bird", "Beast"],
        3,
        4,
    )
    .mutate("{2}{R}")
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::times_this_mutated(),
            },
        )
        .with_text("{T}: This creature deals X damage to any target, where X is the number of times this creature has mutated."),
    )
}
