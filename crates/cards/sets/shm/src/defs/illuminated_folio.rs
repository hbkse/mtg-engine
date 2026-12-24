use crate::helpers::*;
use crate::ids::ILLUMINATED_FOLIO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, SharedQuality, Together};

// Illuminated Folio: {1}, {T}, Reveal two cards from your hand that share a color: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ILLUMINATED_FOLIO, "Illuminated Folio", "{5}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}"),
                    Cost::Tap,
                    // Rules 118.3 / 701.20a / 105.2c.
                    Cost::reveal_cards(
                        ObjectFilter::card_in_hand(),
                        2,
                        vec![Together::Share(SharedQuality::Color)],
                    ),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text(
                "{1}, {T}, Reveal two cards from your hand that share a color: Draw a card.",
            ),
        )
}
