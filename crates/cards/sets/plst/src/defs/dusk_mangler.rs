use crate::helpers::*;
use crate::ids::DUSK_MANGLER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dusk Mangler: As an additional cost to cast this spell, sacrifice a creature, discard a card, or pay 4 life.
// When this creature enters, each opponent sacrifices a creature of their choice, discards a card, and loses 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUSK_MANGLER, "Dusk Mangler", "{5}{B}{B}", &["Horror"], 5, 4)
        // Rules 118.8 / 601.2b: one of the three, the payer's choice.
        .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
            Cost::SacrificeMatching(ObjectFilter::creature()),
            Cost::DiscardCard,
            Cost::PayLife(4),
        ])))
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachOpponent,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
                Effect::Discard {
                    player: PlayerRef::EachOpponent,
                    count: Some(Amount::Fixed(1)),
                },
                lose(4, PlayerRef::EachOpponent),
            ]))
            .with_text("When this creature enters, each opponent sacrifices a creature of their choice, discards a card, and loses 4 life."),
        )
}
