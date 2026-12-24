use crate::helpers::*;
use crate::ids::SMELTING_VAT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Smelting Vat: {1}, {T}, Sacrifice another artifact: Reveal the top eight cards of your library. Put up to two noncreature artifact cards with total mana value less than or equal to the sacrificed artifact's mana value from among them onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SMELTING_VAT, "Smelting Vat", "{4}")
.with_ability(Ability::activated(
    vec![mana("{1}"), Cost::Tap, Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact).you_control().other())],
    vec![],
    Effect::seq(vec![
        Effect::Reveal(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(8)) }),
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(8),
            filter: ObjectFilter::card_in_library().with_type(CardType::Artifact).not_type(CardType::Creature),
            min: 0,
            max: 2,
            destination: CardDestination::Battlefield,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![Together::TotalManaValueAtMost(Amount::Quantity {
                of: Objects::PermanentsPaidForCost,
                what: Quantity::ManaValue,
            })],
        },
    ]),
).with_text("{1}, {T}, Sacrifice another artifact: Reveal the top eight cards of your library. Put up to two noncreature artifact cards with total mana value less than or equal to the sacrificed artifact's mana value from among them onto the battlefield and the rest on the bottom of your library in a random order."))
}
