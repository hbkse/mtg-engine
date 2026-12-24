use crate::helpers::*;
use crate::ids::MEDICINE_BAG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Medicine Bag: {1}, {T}, Discard a card: Regenerate target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MEDICINE_BAG, "Medicine Bag", "{3}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{1}, {T}, Discard a card: Regenerate target creature."),
    )
}
