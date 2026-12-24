use crate::helpers::*;
use crate::ids::ROOTS_OF_WISDOM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Roots of Wisdom: Mill three cards, then return a land card or Elf card from your graveyard to your hand. If you can't, draw a card.
pub fn card() -> CardDefinition {
    let candidates = || {
        ObjectFilter::card_in_graveyard().you_own().any_of(vec![
            ObjectFilter::card_in_graveyard().with_type(CardType::Land),
            ObjectFilter::card_in_graveyard().subtype("Elf"),
        ])
    };
    CardDefinition::sorcery(ROOTS_OF_WISDOM, "Roots of Wisdom", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            // Mandatory: if there is such a card it must be returned.
            Effect::if_else(
                Condition::AmountAtLeast {
                    amount: count(candidates()),
                    n: 1,
                },
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: candidates(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::draw(1),
            ),
        ]),
    )
}
