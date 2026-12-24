use crate::ids::KAVU_LAIR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Kavu Lair: Whenever a creature with power 4 or greater enters, its controller draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KAVU_LAIR, "Kavu Lair", "{2}{G}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature().min_power(4)),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::ControllerOf(That::Triggering),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever a creature with power 4 or greater enters, its controller draws a card.",
        ),
    )
}
