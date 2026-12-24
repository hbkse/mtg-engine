use crate::helpers::*;
use crate::ids::PHYREXIAN_RECLAMATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Phyrexian Reclamation: {1}{B}, Pay 2 life: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PHYREXIAN_RECLAMATION, "Phyrexian Reclamation", "{B}").with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::PayLife(2)],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text(
            "{1}{B}, Pay 2 life: Return target creature card from your graveyard to your hand.",
        ),
    )
}
