use crate::ids::TAINTED_AETHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Tainted Aether: Whenever a creature enters, its controller sacrifices a creature or land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TAINTED_AETHER, "Tainted Aether", "{2}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::creature()),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::ControllerOf(That::Triggering),
                filter: ObjectFilter::creature().with_type(CardType::Land),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature enters, its controller sacrifices a creature or land of their choice."),
    )
}
