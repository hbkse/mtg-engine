use crate::helpers::*;
use crate::ids::ENDBRINGERS_REVEL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Endbringer's Revel: {4}: Return target creature card from a graveyard to its owner's hand. Any player may activate this ability but only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ENDBRINGERS_REVEL, "Endbringer's Revel", "{2}{B}").with_ability(
        // Rule 602.1b: any player may activate it, only as a sorcery.
        Ability::Activated(ActivatedAbility {
            activator: Activator::AnyPlayer,
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![mana("{4}")],
                vec![TargetSpec::object(
                    ObjectFilter::in_zone(FilterZone::Graveyard).with_type(CardType::Creature),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
        })
        .with_text("{4}: Return target creature card from a graveyard to its owner's hand. Any player may activate this ability but only as a sorcery."),
    )
}
