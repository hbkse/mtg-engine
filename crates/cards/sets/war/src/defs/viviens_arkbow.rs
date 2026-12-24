use crate::helpers::*;
use crate::ids::VIVIENS_ARKBOW;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Vivien's Arkbow: {X}, {T}, Discard a card: Look at the top X cards of your library. You may put a creature card with mana value X or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VIVIENS_ARKBOW, "Vivien's Arkbow", "{1}{G}")
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{X}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    filter: ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .max_mana_value_amount(Amount::X),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("{X}, {T}, Discard a card: Look at the top X cards of your library. You may put a creature card with mana value X or less from among them onto the battlefield. Put the rest on the bottom of your library in a random order."),
        )
}
