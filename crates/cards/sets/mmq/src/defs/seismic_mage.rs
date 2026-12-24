use crate::helpers::*;
use crate::ids::SEISMIC_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seismic Mage: {2}{R}, {T}, Discard a card: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEISMIC_MAGE,
        "Seismic Mage",
        "{3}{R}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{R}, {T}, Discard a card: Destroy target land."),
    )
}
