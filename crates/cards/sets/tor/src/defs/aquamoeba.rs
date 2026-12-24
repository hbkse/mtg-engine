use crate::ids::AQUAMOEBA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Aquamoeba: Discard a card: Switch this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AQUAMOEBA,
        "Aquamoeba",
        "{1}{U}",
        &["Elemental", "Beast"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::SwitchPowerToughness),
        )
        .with_text("Discard a card: Switch this creature's power and toughness until end of turn."),
    )
}
