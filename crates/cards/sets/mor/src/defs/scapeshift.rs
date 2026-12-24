use crate::ids::SCAPESHIFT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Scapeshift: Sacrifice any number of lands. Search your library for up to that many land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCAPESHIFT, "Scapeshift", "{2}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 107.1c: "any number" may be none.
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                max: Amount::named("sacrificed"),
                together: vec![],
                destination: CardDestination::BattlefieldTapped,
            },
        ]),
    )
}
