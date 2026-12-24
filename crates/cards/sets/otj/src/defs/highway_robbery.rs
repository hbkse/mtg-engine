use crate::ids::HIGHWAY_ROBBERY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Highway Robbery: You may discard a card or sacrifice a land. If you do, draw two cards.
// Plot {1}{R} (You may pay {1}{R} and exile this card from your hand. Cast it as a sorcery on a later turn without paying its mana cost. Plot only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HIGHWAY_ROBBERY, "Highway Robbery", "{1}{R}")
        .with_ability(Ability::plot("{1}{R}"))
        .spell(
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                    discard: ObjectFilter::card_in_hand(),
                },
                then: Some(Box::new(Effect::draw(2))),
                otherwise: None,
            },
        )
}
