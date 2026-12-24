use crate::ids::DWARVEN_WARRIORS;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dwarven Warriors: {T}: Target creature with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_WARRIORS,
        "Dwarven Warriors",
        "{2}{R}",
        &["Dwarf", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{T}: Target creature with power 2 or less can't be blocked this turn."),
    )
}
