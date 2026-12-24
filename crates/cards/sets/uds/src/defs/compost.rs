use crate::ids::COMPOST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Compost: Whenever a black card is put into an opponent's graveyard from anywhere, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(COMPOST, "Compost", "{1}{G}").with_ability(
        Ability::triggered(
            // Rule 404.2: a card goes to its owner's graveyard; a token
            // isn't a card.
            Trigger::put_into_graveyard_from(
                ObjectFilter::card_in_graveyard()
                    .owned_by(ControllerFilter::Opponent)
                    .color(Color::Black)
                    .token(false),
                FilterZone::Any,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever a black card is put into an opponent's graveyard from anywhere, you may draw a card."),
    )
}
