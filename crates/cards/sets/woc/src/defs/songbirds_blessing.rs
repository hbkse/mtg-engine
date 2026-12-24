use crate::ids::SONGBIRDS_BLESSING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Songbirds' Blessing: Enchant creature
// Whenever enchanted creature attacks, reveal cards from the top of your library until you reveal an Aura card. You may put that card onto the battlefield. If you don't, put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SONGBIRDS_BLESSING,
        "Songbirds' Blessing",
        "{3}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().subtype("Aura"),
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    count: None,
                    choose: None,
                }
                .named("found"),
                // The Aura, the last of the cards revealed. Ruling: one with
                // nothing it can enchant can't be put onto the battlefield.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::named("all revealed")),
                    filter: ObjectFilter::card_in_library()
                        .subtype("Aura")
                        .could_enter_battlefield(ControllerFilter::You),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("put"),
                // "If you don't, put it into your hand."
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::named("put"),
                        n: 0,
                    },
                    Effect::ReturnToHand(Objects::named("found")),
                ),
                // What was put elsewhere has left the library (400.7).
                Effect::PutIntoLibrary {
                    what: Objects::named("all revealed"),
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Whenever enchanted creature attacks, reveal cards from the top of your library until you reveal an Aura card. You may put that card onto the battlefield. If you don't, put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
}
