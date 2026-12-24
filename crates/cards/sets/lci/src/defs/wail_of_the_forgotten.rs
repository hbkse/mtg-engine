use crate::helpers::*;
use crate::ids::WAIL_OF_THE_FORGOTTEN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Wail of the Forgotten: Descend 8 — Choose one. If there are eight or more permanent cards in your graveyard as you cast this spell, choose one or more instead.
// • Return target nonland permanent to its owner's hand.
// • Target opponent discards a card.
// • Look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WAIL_OF_THE_FORGOTTEN, "Wail of the Forgotten", "{U}{B}")
        .modal(vec![
            (
                vec![TargetSpec::object(nonland_permanent())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::opponent()],
                discard_for(1, PlayerRef::Target(0)),
            ),
            (
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(3),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Graveyard,
                    together: vec![],
                },
            ),
        ])
        // Rule 700.2d: judged as it's cast.
        .choosing_more_if(
            Condition::AmountAtLeast {
                amount: count(permanent_card(FilterZone::Graveyard).you_control()),
                n: 8,
            },
            1,
            3,
        )
}
