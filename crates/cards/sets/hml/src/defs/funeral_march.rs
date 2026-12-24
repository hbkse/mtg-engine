use crate::ids::FUNERAL_MARCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Funeral March: Enchant creature
// When enchanted creature leaves the battlefield, its controller sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::aura(FUNERAL_MARCH, "Funeral March", "{1}{B}{B}", ObjectFilter::creature())
        .with_ability(
            // Rule 603.10a: it looks back in time.
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached()),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Triggering,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When enchanted creature leaves the battlefield, its controller sacrifices a creature of their choice."),
        )
}
