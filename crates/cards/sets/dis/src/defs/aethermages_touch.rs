use crate::ids::AETHERMAGES_TOUCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Aethermage's Touch: Reveal the top four cards of your library. You may put a creature card from among them onto the battlefield. It gains "At the beginning of your end step, return this creature to its owner's hand." Then put the rest of the cards revealed this way on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AETHERMAGES_TOUCH, "Aethermage's Touch", "{2}{W}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(4)),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            }.named("taken"),
            // Rule 611.2a: no duration, so it lasts while it is on the battlefield.
            Effect::Continuous {
                what: Objects::named("taken"),
                kind: ContinuousEffectKind::GainAbility(Box::new(
                    Ability::triggered(
                        Trigger::your_end_step(),
                        vec![],
                        Effect::ReturnToHand(Objects::This),
                    )
                    .with_text("At the beginning of your end step, return this creature to its owner's hand."),
                )),
                until_end_of_turn: false,
            },
        ]),
    )
}
