use crate::ids::EARTHS_MIGHTIEST_HEROES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Earth's Mightiest Heroes: Teamwork 5 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 5 or more.)
// Reveal the top eight cards of your library. You may put a creature card from among them onto the battlefield. If this spell was cast using teamwork, put any number of creature cards from among them onto the battlefield instead. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    let reveal = |max: u32| {
        Effect::seq(vec![
            Effect::reveal_top(Amount::Fixed(8)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(8),
                filter: ObjectFilter::card_in_library().with_type(Creature),
                min: 0,
                max,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        ])
    };
    CardDefinition::sorcery(
        EARTHS_MIGHTIEST_HEROES,
        "Earth's Mightiest Heroes",
        "{4}{G}{G}",
    )
    .with_ability(Ability::teamwork(5))
    .spell(
        vec![],
        Effect::if_else(Condition::CastUsingTeamwork, reveal(u32::MAX), reveal(1)),
    )
}
