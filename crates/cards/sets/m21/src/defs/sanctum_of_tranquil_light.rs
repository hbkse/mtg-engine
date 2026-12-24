use crate::helpers::*;
use crate::ids::SANCTUM_OF_TRANQUIL_LIGHT;
use mtg_engine_core::ability::{Ability, ActivatedAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sanctum of Tranquil Light: {5}{W}: Tap target creature. This ability costs {1} less to activate for each Shrine you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SANCTUM_OF_TRANQUIL_LIGHT,
        "Sanctum of Tranquil Light",
        "{W}",
    )
    .legendary()
    .with_subtypes(&["Shrine"])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(shrines_you_control()),
            ..ActivatedAbility::new(
                vec![mana("{5}{W}")],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
        })
        .with_text("{5}{W}: Tap target creature. This ability costs {1} less to activate for each Shrine you control."),
    )
}
