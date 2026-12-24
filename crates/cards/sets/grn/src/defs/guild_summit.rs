use crate::ids::GUILD_SUMMIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Guild Summit: When this enchantment enters, you may tap any number of untapped Gates you control. Draw a card for each Gate tapped this way.
// Whenever a Gate you control enters, draw a card.
pub fn card() -> CardDefinition {
    let gates = || ObjectFilter::permanent().you_control().subtype("Gate");
    CardDefinition::enchantment(GUILD_SUMMIT, "Guild Summit", "{2}{U}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::TapAnyNumber { filter: gates() }.named("tapped"),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("tapped"),
                },
            ]))
            .with_text("When this enchantment enters, you may tap any number of untapped Gates you control. Draw a card for each Gate tapped this way."),
        )
        .with_ability(
            Ability::triggered(Trigger::enters(gates()), vec![], Effect::draw(1))
                .with_text("Whenever a Gate you control enters, draw a card."),
        )
}
