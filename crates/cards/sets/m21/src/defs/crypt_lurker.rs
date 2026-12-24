use crate::ids::CRYPT_LURKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Crypt Lurker: When this creature enters, you may sacrifice a creature or discard a creature card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPT_LURKER, "Crypt Lurker", "{3}{B}", &["Horror"], 3, 4)
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: ObjectFilter::creature(),
                    discard: ObjectFilter::card_in_hand().with_type(Creature),
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            })
            .with_text("When this creature enters, you may sacrifice a creature or discard a creature card. If you do, draw a card."),
        )
}
