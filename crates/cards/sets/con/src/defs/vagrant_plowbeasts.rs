use crate::helpers::*;
use crate::ids::VAGRANT_PLOWBEASTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vagrant Plowbeasts: {1}: Regenerate target creature with power 5 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VAGRANT_PLOWBEASTS,
        "Vagrant Plowbeasts",
        "{5}{G}{W}",
        &["Beast"],
        6,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(ObjectFilter::creature().min_power(5))],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{1}: Regenerate target creature with power 5 or greater."),
    )
}
