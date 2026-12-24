use crate::helpers::*;
use crate::ids::BLASTER_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blaster Mage: {R}, {T}, Discard a card: Destroy target Wall.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLASTER_MAGE,
        "Blaster Mage",
        "{2}{R}",
        &["Human", "Spellshaper"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Wall"),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{R}, {T}, Discard a card: Destroy target Wall."),
    )
}
