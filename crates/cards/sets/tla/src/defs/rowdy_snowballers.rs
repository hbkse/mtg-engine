use crate::helpers::*;
use crate::ids::ROWDY_SNOWBALLERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Rowdy Snowballers: When this creature enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROWDY_SNOWBALLERS,
        "Rowdy Snowballers",
        "{2}{U}",
        &["Human", "Peasant", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            tap_and_stun(Objects::Target(0)),
        )
        .with_text("When this creature enters, tap target creature an opponent controls and put a stun counter on it."),
    )
}
