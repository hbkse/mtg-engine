use crate::helpers::*;
use crate::ids::ELITE_ARRESTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elite Arrester: {1}{U}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_ARRESTER,
        "Elite Arrester",
        "{W}",
        &["Human", "Soldier"],
        0,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}{U}, {T}: Tap target creature."),
    )
}
