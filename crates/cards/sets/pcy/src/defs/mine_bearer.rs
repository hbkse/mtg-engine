use crate::ids::MINE_BEARER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mine Bearer: {T}, Sacrifice this creature: Destroy target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINE_BEARER,
        "Mine Bearer",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice this creature: Destroy target attacking creature."),
    )
}
