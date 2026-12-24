use crate::ids::GOBLIN_SMUGGLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Smuggler: Haste. {T}: Another target creature with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_SMUGGLER,
        "Goblin Smuggler",
        "{2}{R}",
        &["Goblin", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().max_power(2).other(),
            )],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("{T}: Another target creature with power 2 or less can't be blocked this turn."),
    )
}
