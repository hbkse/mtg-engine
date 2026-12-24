use crate::helpers::*;
use crate::ids::FAN_BEARER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fan Bearer: {2}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FAN_BEARER, "Fan Bearer", "{W}", &["Zombie"], 1, 2).with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{2}, {T}: Tap target creature."),
    )
}
