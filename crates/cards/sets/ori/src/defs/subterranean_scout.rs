use crate::ids::SUBTERRANEAN_SCOUT;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Subterranean Scout: When this creature enters, target creature with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUBTERRANEAN_SCOUT,
        "Subterranean Scout",
        "{1}{R}",
        &["Goblin", "Scout"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("When this creature enters, target creature with power 2 or less can't be blocked this turn."),
    )
}
