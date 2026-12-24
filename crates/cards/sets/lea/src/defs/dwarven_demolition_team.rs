use crate::ids::DWARVEN_DEMOLITION_TEAM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dwarven Demolition Team: {T}: Destroy target Wall.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARVEN_DEMOLITION_TEAM,
        "Dwarven Demolition Team",
        "{2}{R}",
        &["Dwarf"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Wall"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target Wall."),
    )
}
