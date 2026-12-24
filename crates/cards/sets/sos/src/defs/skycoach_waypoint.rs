use crate::helpers::*;
use crate::ids::SKYCOACH_WAYPOINT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::TargetSpec;

// Skycoach Waypoint: {T}: Add {C}.
// {3}, {T}: Target creature becomes prepared. (Only creatures with prepare spells can become prepared.)
pub fn card() -> CardDefinition {
    CardDefinition::land(SKYCOACH_WAYPOINT, "Skycoach Waypoint")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::BecomePrepared(Objects::Target(0)),
            )
            .with_text("{3}, {T}: Target creature becomes prepared."),
        )
}
