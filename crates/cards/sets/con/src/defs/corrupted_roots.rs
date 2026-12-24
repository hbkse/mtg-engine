use crate::helpers::*;
use crate::ids::CORRUPTED_ROOTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Corrupted Roots: Enchant Forest or Plains
// Whenever enchanted land becomes tapped, its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CORRUPTED_ROOTS,
        "Corrupted Roots",
        "{B}",
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .subtype("Forest")
            .subtype("Plains"),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            lose(2, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever enchanted land becomes tapped, its controller loses 2 life."),
    )
}
