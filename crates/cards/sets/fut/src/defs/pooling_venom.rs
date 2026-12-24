use crate::helpers::*;
use crate::ids::POOLING_VENOM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Pooling Venom: Enchant land
// Whenever enchanted land becomes tapped, its controller loses 2 life.
// {3}{B}: Destroy enchanted land.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        POOLING_VENOM,
        "Pooling Venom",
        "{1}{B}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            lose(2, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever enchanted land becomes tapped, its controller loses 2 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}")],
            vec![],
            Effect::Destroy(Objects::Attached),
        )
        .with_text("{3}{B}: Destroy enchanted land."),
    )
}
