use crate::helpers::*;
use crate::ids::SKULL_OF_ORM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Skull of Orm: {5}, {T}: Return target enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SKULL_OF_ORM, "Skull of Orm", "{3}").with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Graveyard)
                    .with_type(Enchantment)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{5}, {T}: Return target enchantment card from your graveyard to your hand."),
    )
}
