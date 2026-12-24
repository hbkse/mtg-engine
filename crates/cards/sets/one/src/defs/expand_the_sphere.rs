use crate::ids::EXPAND_THE_SPHERE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Expand the Sphere: Look at the top six cards of your library. Put up to two land cards from among them onto the battlefield tapped and the rest on the bottom of your library in a random order. If you put fewer than two lands onto the battlefield this way, proliferate a number of times equal to the difference. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPAND_THE_SPHERE, "Expand the Sphere", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(6),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: 0,
                max: 2,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }
            .named("taken"),
            // The lands that arrived ("taken"): proliferate 2 - that many times.
            Effect::Repeat {
                times: Amount::Minus(Box::new(Amount::Fixed(2)), Box::new(Amount::named("taken"))),
                effect: Box::new(Effect::Proliferate),
            },
        ]),
    )
}
