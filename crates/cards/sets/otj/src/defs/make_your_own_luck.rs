use crate::ids::MAKE_YOUR_OWN_LUCK;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Make Your Own Luck: Look at the top three cards of your library. You may exile a nonland card from among them. If you do, it becomes plotted. Put the rest into your hand. (You may cast it as a sorcery on a later turn without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAKE_YOUR_OWN_LUCK, "Make Your Own Luck", "{3}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            // The three cards looked at: "the rest" is what's left of them.
            Effect::call(
                "remembered",
                Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(3)),
                },
            ),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::BecomePlotted(Objects::named("taken")),
            Effect::ReturnToHand(Objects::named("remembered")),
        ]),
    )
}
