use crate::ids::FATE_FORETOLD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Fate Foretold: Enchant creature
// When this Aura enters, draw a card.
// When enchanted creature dies, its controller draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FATE_FORETOLD,
        "Fate Foretold",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::ControllerOf(That::Triggering),
                count: Amount::Fixed(1),
            },
        )
        .with_text("When enchanted creature dies, its controller draws a card."),
    )
}
