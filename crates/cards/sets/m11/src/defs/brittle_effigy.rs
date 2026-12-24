use crate::helpers::*;
use crate::ids::BRITTLE_EFFIGY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Brittle Effigy: {4}, {T}, Exile this artifact: Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BRITTLE_EFFIGY, "Brittle Effigy", "{1}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap, Cost::ExileThis],
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{4}, {T}, Exile this artifact: Exile target creature."),
    )
}
