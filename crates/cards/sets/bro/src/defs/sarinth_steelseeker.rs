use crate::helpers::count;
use crate::ids::SARINTH_STEELSEEKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Sarinth Steelseeker: Whenever an artifact you control enters, look at the top card of your library. If it's a land card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    // Rules 608.2c / 400.7: the card looked at, if it's still in the library.
    let left = || ObjectFilter::in_zone(FilterZone::Library).among(Objects::named("remembered"));
    CardDefinition::creature(
        SARINTH_STEELSEEKER,
        "Sarinth Steelseeker",
        "{1}{G}",
        &["Human", "Artificer", "Scout"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().with_type(CardType::Artifact).you_control()),
            vec![],
            Effect::seq(vec![
                Effect::LookAt {
                    what: top(),
                    player: PlayerRef::Controller,
                },
                Effect::call("remembered", top()),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(1),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                // Only if it wasn't put into your hand.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(left()),
                        n: 1,
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::PutIntoGraveyard(Objects::Matching(left()))),
                    },
                ),
            ]),
        )
        .with_text("Whenever an artifact you control enters, look at the top card of your library. If it's a land card, you may reveal it and put it into your hand. If you don't put the card into your hand, you may put it into your graveyard."),
    )
}
