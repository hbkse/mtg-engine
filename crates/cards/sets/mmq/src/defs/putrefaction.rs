use crate::helpers::*;
use crate::ids::PUTREFACTION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Putrefaction: Whenever a player casts a green or white spell, that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PUTREFACTION, "Putrefaction", "{4}{B}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::Any,
                // Either color.
                ObjectFilter::spell()
                    .color(Color::Green)
                    .color(Color::White),
            ),
            vec![],
            discard_for(1, PlayerRef::Triggering),
        )
        .with_text("Whenever a player casts a green or white spell, that player discards a card."),
    )
}
