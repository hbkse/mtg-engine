use crate::ids::GEOMETERS_ARTHROPOD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Geometer's Arthropod: Whenever you cast a spell with {X} in its mana cost, look at the top X cards of your library. Put one of them into your hand and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEOMETERS_ARTHROPOD, "Geometer's Arthropod", "{G}{U}", &["Fractal", "Crab"], 1, 4)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().x_in_mana_cost()),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ValueOfX,
                    }),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever you cast a spell with {X} in its mana cost, look at the top X cards of your library. Put one of them into your hand and the rest on the bottom of your library in a random order."),
        )
}
