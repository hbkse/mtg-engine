use crate::ids::PLANAR_VOID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Planar Void: Whenever another card is put into a graveyard from anywhere, exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PLANAR_VOID, "Planar Void", "{B}").with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::card_in_graveyard().token(false).other(),
                FilterZone::Any,
            ),
            vec![],
            Effect::exile(Objects::Triggering),
        )
        .with_text("Whenever another card is put into a graveyard from anywhere, exile that card."),
    )
}
