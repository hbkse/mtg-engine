use crate::helpers::*;
use crate::ids::WINTERNIGHT_STORIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Winternight Stories: Draw three cards. Then discard two cards unless you discard a creature card.
// Harmonize {4}{U} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WINTERNIGHT_STORIES, "Winternight Stories", "{2}{U}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                // Rule 118.12: discard two unless you discard a creature card.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::DiscardMatching {
                        filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                    },
                    then: None,
                    otherwise: Some(Box::new(discard(2))),
                },
            ]),
        )
        .with_ability(Ability::harmonize("{4}{U}"))
}
