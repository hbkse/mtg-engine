use crate::ids::AEROMOEBA;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Aeromoeba: Flying
// Discard a card: Switch this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AEROMOEBA,
        "Aeromoeba",
        "{3}{U}",
        &["Elemental", "Beast"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::SwitchPowerToughness),
        )
        .with_text("Discard a card: Switch this creature's power and toughness until end of turn."),
    )
}
