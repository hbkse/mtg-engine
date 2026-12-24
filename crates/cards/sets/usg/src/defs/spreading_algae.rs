use crate::ids::SPREADING_ALGAE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spreading Algae: Enchant Swamp
// When enchanted land becomes tapped, destroy it.
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SPREADING_ALGAE,
        "Spreading Algae",
        "{G}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .subtype("Swamp"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::Destroy(Objects::Triggering),
        )
        .with_text("When enchanted land becomes tapped, destroy it."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    )
}
