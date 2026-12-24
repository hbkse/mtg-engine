use crate::helpers::*;
use crate::ids::EXCAVATING_ANURID;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Excavating Anurid: When this creature enters, you may sacrifice a land. If you do, draw a card.
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXCAVATING_ANURID,
        "Excavating Anurid",
        "{4}{G}",
        &["Frog", "Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
            },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice a land. If you do, draw a card."),
    )
    .with_ability(threshold_pump(1, 1))
    .with_ability(threshold_keyword(Keyword::Vigilance))
}
